import type { FrameHost } from './frame-host';
import type { Watchdog } from './watchdog';

/** One plugin's frame: the host and the watchdog that is the only thing to start or stop it. */
export class Frame {
  constructor(
    readonly host: FrameHost,
    readonly watchdog: Watchdog,
  ) {}

  close() {
    this.watchdog.close();
  }
}
