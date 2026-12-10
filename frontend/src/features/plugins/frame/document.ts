import {
  gateWorker,
  type Hello,
  hostHello,
  parseWorkerMessage,
} from '@hestia/ui/host';
import { convertFileSrc } from '@tauri-apps/api/core';
import { logger } from '@/lib/log';
import { Bridge } from './bridge';
import { liveDaemon, type PluginDaemon } from './daemon';

const log = logger('plugin-ui');
const SCHEME = 'hestia-plugin';
const MEMBER = /^assets(\/[\w-][\w.-]*)+$/;

/**
 * Where a `Frame` page is served: a `.html` member of the plugin's `assets/`, named by a path of
 * plain segments, at the digest its frame runs. Anything else is not a page.
 */
export function pageUrl(
  plugin: string,
  digest: string,
  src: string,
): string | undefined {
  return MEMBER.test(src) && src.toLowerCase().endsWith('.html')
    ? `${convertFileSrc('', SCHEME)}${plugin}/${digest}/${src}`
    : undefined;
}

/**
 * Gives a `Frame` page the same bridge as the plugin's module, as the plugin and nobody else, over
 * a port the host transfers once, to the document the iframe holds at its first `load`: the host
 * reads no window message. The page's first message on it is judged like a module's hello, and a
 * page built for another version is refused (`onRefused`) and answered nothing. Only a navigation
 * after that first load is cut off: the new document is never handed the port, and the old
 * bridge's daemon subscriptions end at once. The host cannot see a press inside the page, so its
 * `navigate` is refused. Returns the way to end it.
 */
export function joinPage(
  frame: HTMLIFrameElement,
  plugin: string,
  daemon: PluginDaemon = liveDaemon,
  onRefused: () => void = () => {},
  ours: Hello = hostHello(),
): () => void {
  let end = () => {};
  let joined = false;
  const loaded = () => {
    end();
    end = () => {};
    if (joined || !frame.contentWindow) return;
    joined = true;
    const channel = new MessageChannel();
    const bridge = new Bridge(
      { post: (message) => channel.port1.postMessage(message) },
      plugin,
      daemon,
      () => undefined,
      () => false,
    );
    const gate = gateWorker(ours, () => false);
    let welcomed = false;
    channel.port1.onmessage = ({ data }) => {
      const message = parseWorkerMessage(data);
      if (!message) return;
      if (welcomed) {
        bridge.handle(message);
        return;
      }
      if (message.type !== 'hello') return;
      const verdict = gate.hello(message.hello);
      if (verdict?.ok) {
        welcomed = true;
      } else if (verdict) {
        log.warn({ plugin, reason: verdict.reason }, 'page hello refused');
        end();
        onRefused();
      }
    };
    end = () => {
      bridge.close();
      channel.port1.close();
    };
    frame.contentWindow.postMessage({ type: 'init' }, '*', [channel.port2]);
  };
  frame.addEventListener('load', loaded);
  return () => {
    frame.removeEventListener('load', loaded);
    end();
  };
}
