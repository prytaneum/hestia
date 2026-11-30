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

/** The frame side of the host's link: one `init` from the parent hands over the control port, and every later order arrives on it. */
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
