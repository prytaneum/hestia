import { logger } from '@/lib/log';
import type { Frame } from './frame';
import type { Unsubscribe } from './frame-host';

export const FRAME_LIMIT = 6;
export const IDLE_MS = 5 * 60 * 1000;

const log = logger('plugin-ui');

export type CloseReason = 'idle' | 'evicted' | 'closed';

interface Live {
  frame: Frame;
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
  readonly #changes = new Set<() => void>();
  #keepLive = new Set<string>();
  #tick = 0;

  constructor(
    private readonly create: (plugin: string) => Frame,
    private readonly limit = FRAME_LIMIT,
    private readonly idle = IDLE_MS,
  ) {}

  subscribe = (listener: () => void) => {
    this.#changes.add(listener);
    return () => void this.#changes.delete(listener);
  };

  plugins(): string[] {
    return [...this.#live.keys()];
  }

  get(plugin: string): Frame | undefined {
    return this.#live.get(plugin)?.frame;
  }

  keepLive(plugins: Iterable<string>) {
    this.#keepLive = new Set(plugins);
    for (const [plugin, live] of this.#live) this.#settle(plugin, live);
  }

  /** Starts the kept-live plugins in the order given until the cap is reached. */
  launch(plugins: readonly string[]) {
    this.keepLive(plugins);
    for (const plugin of plugins) if (!this.start(plugin)) break;
  }

  show(plugin: string, root: string): Frame | null {
    const live = this.#live.get(plugin) ?? this.#admit(plugin, true);
    if (!live) return null;
    live.roots.add(root);
    live.shown = ++this.#tick;
    this.#settle(plugin, live);
    return live.frame;
  }

  /** Brings the plugin's frame up without a root; `mayEvict` lets it take an idle frame's slot. */
  start(plugin: string, mayEvict = false): Frame | null {
    const live = this.#live.get(plugin) ?? this.#admit(plugin, mayEvict);
    if (!live) return null;
    this.#settle(plugin, live);
    return live.frame;
  }

  hide(plugin: string, root: string) {
    const live = this.#live.get(plugin);
    if (!live?.roots.delete(root)) return;
    this.#settle(plugin, live);
    if (live.roots.size === 0) this.#changed();
  }

  close(plugin: string) {
    this.#close(plugin, 'closed');
  }

  /** Closes the frame when nothing of the plugin is visible and it is not kept live. */
  release(plugin: string) {
    const live = this.#live.get(plugin);
    if (live && live.roots.size === 0 && !this.#keepLive.has(plugin)) {
      this.#close(plugin, 'closed');
    }
  }

  /** Swaps the frame for a fresh one, so each root that was shown on it is shown on the new one. */
  replace(plugin: string) {
    const live = this.#live.get(plugin);
    if (!live) return;
    this.#close(plugin, 'closed');
    const next = this.#admit(plugin, false);
    if (!next) return;
    next.roots = live.roots;
    this.#settle(plugin, next);
    this.#changed();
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
      frame: this.create(plugin),
      roots: new Set(),
      shown: ++this.#tick,
      timer: undefined,
    };
    this.#live.set(plugin, live);
    this.#changed();
    return live;
  }

  #changed() {
    for (const listener of this.#changes) listener();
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
    live.frame.close();
    log.info({ plugin, reason }, 'plugin frame closed');
    for (const listener of this.#listeners) listener(plugin, reason);
    this.#changed();
  }
}
