import type { ToWorker } from '@hestia/ui/host';

export type Unsubscribe = () => void;

/** Messages coming back are untrusted and unparsed; the receiver validates each one. */
export interface FrameHost {
  /** The bundle digest the frame was last started at; empty before the first start. */
  readonly digest: string;
  start(plugin: string, digest: string): void;
  post(message: ToWorker): void;
  terminate(): void;
  onMessage(listener: (message: unknown) => void): Unsubscribe;
}
