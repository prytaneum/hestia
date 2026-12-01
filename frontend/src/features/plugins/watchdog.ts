import { parseWorkerMessage } from '@hestia/ui/host';
import { logger } from '@/lib/log';
import type { FrameHost, Unsubscribe } from './frame-host';

const log = logger('plugin-ui');

export const PING_MS = 1000;
export const SILENCE_MS = 5000;
export const KILL_LIMIT = 3;
export const KILL_WINDOW_MS = 10 * 60_000;
export type Phase = 'live' | 'unresponsive' | 'paused' | 'stopped';

/** Kept outside the watchdog so the count survives a frame being closed and made again. */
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

export interface WatchdogOptions {
  plugin: string;
  digest: string;
  /** Persists the pause; the watchdog starts nothing more until `start` is called again. */
  onPause: () => void;
  /** A fresh worker replaced a killed one, so the roots it drew are gone. */
  onFresh?: () => void;
  kills?: KillHistory;
}

/**
 * Pings the worker each second and kills it after five seconds of silence. The first kill
 * of a streak brings up one fresh worker by itself; after that the user decides (Restart).
 * Three kills in ten minutes pause the plugin's UI.
 */
export class Watchdog {
  phase: Phase = 'stopped';
  version = 0;
  readonly #listeners = new Set<() => void>();
  readonly #kills: KillHistory;
  #stops: Unsubscribe[] = [];
  #timer: ReturnType<typeof setInterval> | undefined;
  #heard = 0;
  #retried = false;
  #running = false;

  constructor(
    private readonly host: FrameHost,
    private readonly options: WatchdogOptions,
  ) {
    this.#kills = options.kills ?? new KillHistory();
  }

  subscribe = (listener: () => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };

  start() {
    if (this.phase === 'live' || this.phase === 'unresponsive') return;
    this.#retried = false;
    this.#stops = [
      this.host.onMessage((raw) => {
        if (parseWorkerMessage(raw)?.type === 'pong') this.#answered();
      }),
      this.host.onSilence(() => this.#kill('frame went silent')),
    ];
    this.#launch();
    this.#set('live');
  }

  restart() {
    if (this.phase !== 'unresponsive') return;
    log.info({ plugin: this.options.plugin }, 'worker restarted by the user');
    this.host.terminate();
    this.#retried = true;
    this.#launch();
    this.options.onFresh?.();
  }

  stop() {
    this.#halt();
    this.host.terminate();
    this.#set('stopped');
  }

  #launch() {
    this.#heard = Date.now();
    this.#running = true;
    this.host.start(this.options.plugin, this.options.digest);
    this.#timer ??= setInterval(() => this.#ping(), PING_MS);
  }

  #halt() {
    this.#running = false;
    clearInterval(this.#timer);
    this.#timer = undefined;
    for (const stop of this.#stops) stop();
    this.#stops = [];
  }

  #ping() {
    this.host.post({ type: 'ping' });
    if (Date.now() - this.#heard >= SILENCE_MS)
      this.#kill('no answer to pings');
  }

  #answered() {
    if (!this.#running) return;
    this.#heard = Date.now();
    this.#retried = false;
    if (this.phase === 'unresponsive') this.#set('live');
  }

  #kill(reason: string) {
    if (!this.#running) return;
    this.#running = false;
    clearInterval(this.#timer);
    this.#timer = undefined;
    this.host.terminate();
    const { plugin } = this.options;
    const recent = this.#kills.record(Date.now());
    log.warn({ plugin, reason, recent }, 'worker killed');
    if (recent >= KILL_LIMIT) {
      this.#kills.clear();
      this.#halt();
      this.#set('paused');
      this.options.onPause();
      return;
    }
    this.#set('unresponsive');
    if (this.#retried) return;
    this.#retried = true;
    this.#launch();
    this.options.onFresh?.();
  }

  #set(phase: Phase) {
    this.phase = phase;
    this.version++;
    for (const listener of this.#listeners) listener();
  }
}
