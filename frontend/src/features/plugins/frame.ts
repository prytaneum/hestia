import type { FrameHost, Unsubscribe } from './frame-host';
import type { Watchdog } from './watchdog';

/** One plugin's frame: the host and the watchdog that is the only thing to start or stop it. */
export class Frame {
  unavailable = false;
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
