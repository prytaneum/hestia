import type { FrameHost, Unsubscribe } from './frame-host';
import type { Watchdog } from './watchdog';

/** What the daemon serves of the plugin's package: whether it may show pages, and which. */
export interface Served {
  readonly frame: boolean;
  readonly pages: readonly string[];
}

export const NOTHING_SERVED: Served = { frame: false, pages: [] };

/** One plugin's frame: the host and the watchdog that is the only thing to start or stop it. */
export class Frame {
  unavailable = false;
  served = NOTHING_SERVED;
  readonly #listeners = new Set<() => void>();

  constructor(
    readonly host: FrameHost,
    readonly watchdog: Watchdog,
  ) {}

  fail() {
    this.unavailable = true;
    for (const listener of this.#listeners) listener();
  }

  onUnavailable(listener: () => void): Unsubscribe {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  }

  close() {
    this.watchdog.close();
  }
}
