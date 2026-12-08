import { parseWorkerMessage } from '@hestia/ui/host';
import { convertFileSrc } from '@tauri-apps/api/core';
import { Bridge } from './bridge';
import { liveDaemon, type PluginDaemon } from './daemon';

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
 * a port the host transfers once the first document has loaded: the host reads no window message.
 * A page that navigates itself is never handed the port, which would be another document's.
 * The host cannot see a press inside the page, so its `navigate` is refused. Returns the way to
 * end it.
 */
export function joinPage(
  frame: HTMLIFrameElement,
  plugin: string,
  daemon: PluginDaemon = liveDaemon,
): () => void {
  let end = () => {};
  const loaded = () => {
    if (!frame.contentWindow) return;
    const channel = new MessageChannel();
    const bridge = new Bridge(
      { post: (message) => channel.port1.postMessage(message) },
      plugin,
      daemon,
      () => undefined,
      () => false,
    );
    channel.port1.onmessage = ({ data }) => {
      const message = parseWorkerMessage(data);
      if (message) bridge.handle(message);
    };
    end = () => {
      bridge.close();
      channel.port1.close();
    };
    frame.contentWindow.postMessage({ type: 'init' }, '*', [channel.port2]);
  };
  frame.addEventListener('load', loaded, { once: true });
  return () => {
    frame.removeEventListener('load', loaded);
    end();
  };
}
