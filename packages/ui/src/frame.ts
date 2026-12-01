import type { FromFrame, ToFrame } from './protocol';

export interface WorkerHandle {
  postMessage(message: unknown, transfer: Transferable[]): void;
  terminate(): void;
}

interface Incoming {
  data: unknown;
  source: unknown;
  ports: readonly MessagePort[];
}

export interface FrameEnvironment {
  window: {
    parent: unknown;
    addEventListener(
      type: 'message',
      listener: (event: Incoming) => void,
    ): void;
    removeEventListener(
      type: 'message',
      listener: (event: Incoming) => void,
    ): void;
  };
  entry: string;
  spawn(source: string, onError: (message: string) => void): WorkerHandle;
}

/** The frame document carries the entry as base64 of its UTF-8, so no byte of it can end the element. */
export function decodeEntry(encoded: string): string {
  return new TextDecoder().decode(
    Uint8Array.from(atob(encoded), (char) => char.charCodeAt(0)),
  );
}

/** Takes the control port from the parent's first `init`; later orders arrive on it. */
export function bootstrap({ window, entry, spawn }: FrameEnvironment) {
  const init = (event: Incoming) => {
    const { type } = (event.data ?? {}) as { type?: unknown };
    const [control] = event.ports;
    if (event.source !== window.parent || type !== 'init' || !control) return;
    window.removeEventListener('message', init);

    let worker: WorkerHandle | undefined;
    const stop = () => {
      worker?.terminate();
      worker = undefined;
    };
    control.onmessage = ({ data, ports: [bridge] }: MessageEvent<ToFrame>) => {
      if (data.type === 'terminate') {
        stop();
      } else if (data.type === 'start' && bridge) {
        stop();
        worker = spawn(entry, (message) =>
          control.postMessage({ type: 'crashed', message } satisfies FromFrame),
        );
        worker.postMessage({ type: 'start', environment: data.environment }, [
          bridge,
        ]);
      }
    };
  };
  window.addEventListener('message', init);
}
