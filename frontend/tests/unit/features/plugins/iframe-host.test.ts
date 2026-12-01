import type { Environment, ToFrame, ToWorker } from '@hestia/ui/host';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { IframeHost } from '@/features/plugins/iframe-host';

vi.mock('@tauri-apps/api/core', () => ({
  convertFileSrc: (path: string, scheme: string) =>
    `${scheme}://localhost/${path}`,
}));

vi.mock('@/lib/log', () => ({
  logger: () => ({ warn: vi.fn(), info: vi.fn(), debug: vi.fn() }),
}));

const environment: Environment = {
  appearance: 'dark',
  locale: 'en',
  direction: 'ltr',
  messages: { greeting: 'Hello' },
  fallback: { locale: 'en', messages: { greeting: 'Hello' } },
};

const render: ToWorker = {
  type: 'render',
  root: 'a',
  kind: 'page',
  id: 'main',
  entry: null,
};

/** The frame's side of the handshake: the ports the host transfers, in order. */
function frameOf(host: IframeHost, digest: string) {
  host.start('tour', digest);
  const element = document.querySelector('iframe');
  if (!element?.contentWindow) throw new Error('no frame');
  const posted = vi.spyOn(element.contentWindow, 'postMessage');
  return { element, posted };
}

afterEach(() => {
  document.body.replaceChildren();
});

describe('IframeHost', () => {
  it('hands the frame two ports and speaks only over them, whoever else posts to the window', async () => {
    const host = new IframeHost();
    const heard = vi.fn();
    const silent = vi.fn();
    host.onMessage(heard);
    host.onSilence(silent);
    const digest = 'ab'.repeat(32);
    const { element, posted } = frameOf(host, digest);

    expect(element.getAttribute('sandbox')).toBe('allow-scripts');
    expect(element.src).toBe(`hestia-plugin://localhost/tour/${digest}/frame.html`);
    host.post(render);
    host.post({ type: 'environment', environment });
    expect(posted).not.toHaveBeenCalled();

    element.dispatchEvent(new Event('load'));
    const [init, target, transfer] = posted.mock.calls[0] as unknown as [
      unknown,
      string,
      MessagePort[],
    ];
    expect(init).toEqual({ type: 'init' });
    expect(target).toBe('*');
    const [control] = transfer;

    const started = new Promise<{ order: ToFrame; bridge: MessagePort }>(
      (resolve) => {
        control.onmessage = (event) =>
          resolve({
            order: event.data,
            bridge: (event as MessageEvent).ports[0],
          });
      },
    );
    const { order, bridge } = await started;
    expect(order).toEqual({ type: 'start', environment });

    const arrived: unknown[] = [];
    bridge.onmessage = (event) => arrived.push(event.data);
    host.post({ type: 'ping' });
    await vi.waitFor(() => expect(arrived).toEqual([render, { type: 'ping' }]));

    bridge.postMessage({ type: 'pong' });
    await vi.waitFor(() => expect(heard).toHaveBeenCalledWith({ type: 'pong' }));

    window.dispatchEvent(
      new MessageEvent('message', { data: { type: 'pong' }, source: window }),
    );
    window.dispatchEvent(
      new MessageEvent('message', {
        data: { type: 'hello' },
        source: element.contentWindow,
      }),
    );
    expect(heard).toHaveBeenCalledTimes(1);

    control.postMessage({ type: 'crashed', message: 'boom' });
    await vi.waitFor(() => expect(silent).toHaveBeenCalledTimes(1));

    host.terminate();
    expect(host.terminated).toBe(true);
    expect(document.querySelector('iframe')).toBeNull();
  });
});
