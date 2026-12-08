import type { FrameHost } from './frame-host';
import type { Watchdog } from './watchdog';

/** One plugin's frame: the host and the watchdog that is the only thing to start or stop it. */
export class Frame {
  /** The plugin's bundle could not be fetched, so the watchdog has nothing to start. */
  unavailable = false;

  constructor(
    readonly host: FrameHost,
    readonly watchdog: Watchdog,
  ) {}

  close() {
    this.watchdog.close();
  }
}
