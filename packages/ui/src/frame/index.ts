import { createBridge } from '../module/bridge';
import type { ToWorker } from '../shared/protocol';
import { bind } from '../wire/client';
import { type Embedded, onInit } from './init';

export { request, run } from '../module/calls';
export { fetch } from '../module/fetch';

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
