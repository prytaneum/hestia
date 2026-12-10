import { createBridge } from './bridge';
import { type Embedded, onInit } from './init';
import type { ToWorker } from './protocol';
import { bind } from './wire/client';

export { request, run } from './calls';
export { fetch } from './fetch';

export type Page = Embedded;

/**
 * Joins a page shown in a `Frame` to Hestia: the host's first `init` message carries the port
 * every call then travels on, over the same bridge and limits as the plugin's module. Resolves
 * once `request`, `run`, `fetch` and the generated `@hestia/ui/api/*` modules can be called.
 * `navigate` is not offered: the host cannot see a press inside the page, so it refuses it.
 */
export function connect(page: Page = window): Promise<void> {
  return new Promise((resolve) => {
    onInit(page, (port) => {
      const bridge = createBridge((message) => port.postMessage(message));
      port.onmessage = ({ data }: MessageEvent<ToWorker>) =>
        bridge.receive(data);
      bind(bridge.host);
      resolve();
    });
  });
}
