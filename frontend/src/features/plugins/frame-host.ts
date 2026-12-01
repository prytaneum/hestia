import type { ToWorker } from '@hestia/ui/host';

export type Unsubscribe = () => void;

/** Messages coming back are untrusted and unparsed; the receiver validates each one. */
export interface FrameHost {
  start(plugin: string, digest: string): void;
  post(message: ToWorker): void;
  terminate(): void;
  onMessage(listener: (message: unknown) => void): Unsubscribe;
  onSilence(listener: () => void): Unsubscribe;
}
