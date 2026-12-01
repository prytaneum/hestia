import { logger } from '@/lib/log';
import type { FrameHost, Unsubscribe } from './frame-host';

export const FRAME_LIMIT = 6;
export const IDLE_MS = 5 * 60 * 1000;

const log = logger('plugin-ui');

export type CloseReason = 'idle' | 'evicted' | 'closed';

interface Live {
  host: FrameHost;
  watchdogs: Set<{ stop(): void }>;
  roots: Set<string>;
  shown: number;
  timer: ReturnType<typeof setTimeout> | undefined;
}

/**
 * One hidden frame per plugin. A frame is created when a root is first shown and removed
 * `idle` ms after the last root closes, unless the plugin is kept live. At most `limit` frames
 * are live; a frame with a visible root is never closed to make room, so a `null` answer means
 * the caller draws a placeholder.
 */
export class Frames {
  readonly #live = new Map<string, Live>();
  readonly #listeners = new Set<
    (plugin: string, reason: CloseReason) => void
  >();
  #keepLive = new Set<string>();
  #tick = 0;

  constructor(
    private readonly create: (plugin: string) => FrameHost,
    private readonly limit = FRAME_LIMIT,
    private readonly idle = IDLE_MS,
  ) {}

  plugins(): string[] {
    return [...this.#live.keys()];
  }

  /** The plugins whose frames outlive their last root, as the user's keep-live choices name them. */
  keepLive(plugins: Iterable<string>) {
    this.#keepLive = new Set(plugins);
    for (const [plugin, live] of this.#live) this.#settle(plugin, live);
  }

  /** A frame for a root about to be drawn, closing an idle one if the cap needs the room. */
  show(plugin: string, root: string): FrameHost | null {
    const live = this.#live.get(plugin) ?? this.#admit(plugin, true);
    if (!live) return null;
    live.roots.add(root);
    live.shown = ++this.#tick;
    this.#settle(plugin, live);
    return live.host;
  }

  /** A frame with no root, as a keep-live widget wants at launch; never closes another. */
  start(plugin: string): FrameHost | null {
    const live = this.#live.get(plugin) ?? this.#admit(plugin, false);
    if (!live) return null;
    this.#settle(plugin, live);
    return live.host;
  }

  hide(plugin: string, root: string) {
    const live = this.#live.get(plugin);
    if (!live?.roots.delete(root)) return;
    this.#settle(plugin, live);
  }

  close(plugin: string) {
    this.#close(plugin, 'closed');
  }

  /** Stops `watchdog` when the plugin's frame closes, so it cannot start the frame again outside the cap. */
  watch(plugin: string, watchdog: { stop(): void }) {
    this.#live.get(plugin)?.watchdogs.add(watchdog);
  }

  onClose(
    listener: (plugin: string, reason: CloseReason) => void,
  ): Unsubscribe {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  }

  #admit(plugin: string, mayEvict: boolean): Live | undefined {
    if (this.#live.size >= this.limit && !(mayEvict && this.#evict())) {
      log.info({ plugin }, 'no room for a plugin frame');
      return undefined;
    }
    const live: Live = {
      host: this.create(plugin),
      watchdogs: new Set(),
      roots: new Set(),
      shown: ++this.#tick,
      timer: undefined,
    };
    this.#live.set(plugin, live);
    return live;
  }

  #evict(): boolean {
    const idle = [...this.#live].filter(([, live]) => live.roots.size === 0);
    idle.sort(
      ([a, left], [b, right]) =>
        Number(this.#keepLive.has(a)) - Number(this.#keepLive.has(b)) ||
        left.shown - right.shown,
    );
    const [victim] = idle;
    if (!victim) return false;
    this.#close(victim[0], 'evicted');
    return true;
  }

  #settle(plugin: string, live: Live) {
    clearTimeout(live.timer);
    live.timer = undefined;
    if (live.roots.size > 0 || this.#keepLive.has(plugin)) return;
    live.timer = setTimeout(() => this.#close(plugin, 'idle'), this.idle);
  }

  #close(plugin: string, reason: CloseReason) {
    const live = this.#live.get(plugin);
    if (!live) return;
    clearTimeout(live.timer);
    this.#live.delete(plugin);
    for (const watchdog of live.watchdogs) watchdog.stop();
    live.host.terminate();
    log.info({ plugin, reason }, 'plugin frame closed');
    for (const listener of this.#listeners) listener(plugin, reason);
  }
}
