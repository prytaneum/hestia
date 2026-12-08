import { createBridge } from './bridge';
import type { ToWorker } from './protocol';
import { bind } from './wire/client';

export { request, run } from './calls';
export { fetch } from './fetch';

interface Incoming {
  data: unknown;
  source: unknown;
  ports: readonly MessagePort[];
}

export interface Page {
  parent: unknown;
  addEventListener(type: 'message', listener: (event: Incoming) => void): void;
  removeEventListener(
    type: 'message',
    listener: (event: Incoming) => void,
  ): void;
}

/**
 * Joins a page shown in a `Frame` to Hestia: the host's first `init` message carries the port
 * every call then travels on, over the same bridge and limits as the plugin's module. Resolves
 * once `request`, `run`, `fetch` and the generated `@hestia/ui/api/*` modules can be called.
 * `navigate` is not offered: the host cannot see a press inside the page, so it refuses it.
 */
export function connect(page: Page = window): Promise<void> {
  return new Promise((resolve) => {
    const init = (event: Incoming) => {
      const { type } = (event.data ?? {}) as { type?: unknown };
      const [port] = event.ports;
      if (event.source !== page.parent || type !== 'init' || !port) return;
      page.removeEventListener('message', init);
      const bridge = createBridge((message) => port.postMessage(message));
      port.onmessage = ({ data }: MessageEvent<ToWorker>) =>
        bridge.receive(data);
      bind(bridge.host);
      resolve();
    };
    page.addEventListener('message', init);
  });
}
