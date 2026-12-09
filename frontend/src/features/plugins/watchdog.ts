import { parseWorkerMessage } from '@hestia/ui/host';
import { logger } from '@/lib/log';
import type { FrameHost, Unsubscribe } from './frame-host';

const log = logger('plugin-ui');

export const PING_MS = 1000;
export const SILENCE_MS = 5000;
export const KILL_LIMIT = 3;
export const KILL_WINDOW_MS = 10 * 60_000;
export type Phase = 'live' | 'unresponsive' | 'paused' | 'stopped';

export class KillHistory {
  #times: number[] = [];

  record(now: number): number {
    this.#times = this.#times.filter((time) => now - time < KILL_WINDOW_MS);
    this.#times.push(now);
    return this.#times.length;
  }

  clear() {
    this.#times = [];
  }
}

export interface WatchdogHandlers {
  onPause: () => Promise<unknown>;
  onFresh?: () => void;
}

const histories = new Map<string, KillHistory>();

export function forgetKills(plugin: string) {
  for (const key of histories.keys()) {
    if (key.startsWith(`${plugin}:`)) histories.delete(key);
  }
}

/** A hung `Frame` page counts as a worker kill; the plugin is paused at once, which starts its history afresh. */
export function recordPageKill(plugin: string, digest: string): number {
  const history = historyOf(plugin, digest);
  const recent = history.record(Date.now());
  history.clear();
  return recent;
}

function historyOf(plugin: string, digest: string): KillHistory {
  const key = `${plugin}:${digest}`;
  let found = histories.get(key);
  if (!found) {
    found = new KillHistory();
    histories.set(key, found);
  }
  return found;
}

/**
 * The only caller of `host.start` and `host.terminate`. It starts nothing until `bind` has said
 * which bundle to run, and nothing at all once `close` was called.
 */
export class Watchdog {
  phase: Phase = 'stopped';
  readonly #listeners = new Set<() => void>();
  #bundle: { digest: string; kills: KillHistory } | undefined;
  #handlers: WatchdogHandlers | undefined;
  #stops: Unsubscribe[] = [];
  #timer: ReturnType<typeof setInterval> | undefined;
  #pinged: number | undefined;
  #greeted = false;
  #retried = false;
  #running = false;
  #waiting = false;
  #closed = false;

  constructor(
    private readonly host: FrameHost,
    readonly plugin: string,
  ) {}

  subscribe = (listener: () => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };

  get digest(): string | undefined {
    return this.#bundle?.digest;
  }

  bind(digest: string) {
    if (this.#bundle) return;
    this.#bundle = { digest, kills: historyOf(this.plugin, digest) };
    if (!this.#waiting) return;
    this.#waiting = false;
    this.#launch();
  }

  start(handlers: WatchdogHandlers) {
    if (this.#closed) return;
    if (this.phase === 'live' || this.phase === 'unresponsive') return;
    this.#handlers = handlers;
    this.#retried = false;
    this.#stops = [
      this.host.onMessage((raw) => {
        const type = parseWorkerMessage(raw)?.type;
        if (type === 'hello') this.#greeted = true;
        else if (type === 'pong') this.#answered();
      }),
    ];
    this.#launch();
    this.#set('live');
  }

  restart() {
    if (this.phase !== 'unresponsive') return;
    log.info({ plugin: this.plugin }, 'worker restarted by the user');
    this.host.terminate();
    this.#retried = true;
    this.#launch();
  }

  stop() {
    this.#halt();
    this.host.terminate();
    this.#set('stopped');
  }

  close() {
    this.#closed = true;
    this.stop();
  }

  #launch() {
    if (!this.#bundle) {
      this.#waiting = true;
      return;
    }
    this.#pinged = undefined;
    this.#greeted = false;
    this.#running = true;
    this.host.start(this.plugin, this.#bundle.digest);
    this.#timer ??= setInterval(() => this.#ping(), PING_MS);
    this.#handlers?.onFresh?.();
  }

  #halt() {
    this.#waiting = false;
    this.#running = false;
    clearInterval(this.#timer);
    this.#timer = undefined;
    for (const stop of this.#stops) stop();
    this.#stops = [];
  }

  #ping() {
    const now = Date.now();
    if (this.#pinged !== undefined && now - this.#pinged >= SILENCE_MS)
      return this.#kill('no answer to pings');
    this.#pinged ??= now;
    this.host.post({ type: 'ping' });
  }

  #answered() {
    if (!this.#running || !this.#greeted) return;
    this.#pinged = undefined;
    this.#retried = false;
    if (this.phase === 'unresponsive') this.#set('live');
  }

  #kill(reason: string) {
    const handlers = this.#handlers;
    const bundle = this.#bundle;
    if (!this.#running || !handlers || !bundle) return;
    this.#running = false;
    clearInterval(this.#timer);
    this.#timer = undefined;
    this.host.terminate();
    const { plugin } = this;
    const recent = bundle.kills.record(Date.now());
    log.warn({ plugin, reason, recent }, 'worker killed');
    if (recent >= KILL_LIMIT) {
      bundle.kills.clear();
      this.#halt();
      this.#set('paused');
      handlers.onPause().catch(() => {
        log.warn({ plugin }, 'pause was not stored');
        this.stop();
      });
      return;
    }
    this.#set('unresponsive');
    if (this.#retried) return;
    this.#retried = true;
    this.#launch();
  }

  #set(phase: Phase) {
    this.phase = phase;
    for (const listener of this.#listeners) listener();
  }
}
