import { hostHello, tagOf } from '@hestia/ui/host';
import { act, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { joinPage } from '@/features/plugins/document';
import { Receiver, RemoteRootView } from '@/features/plugins/receiver';
import {
  element,
  fakeFrame,
  insert,
  mutate,
  ROOT,
} from '../../../support/frame';
import { fakePluginDaemon } from '../../../support/plugin-daemon';

vi.mock('@tauri-apps/api/core', () => ({
  convertFileSrc: (path: string, scheme: string) =>
    `${scheme}://localhost/${path}`,
}));

const digest = 'ab'.repeat(32);

function framed(src: string) {
  const frame = fakeFrame();
  frame.start('watcher', digest);
  const receiver = new Receiver(frame, 'watcher');
  receiver.mount('r1', 'page', 'home', null);
  render(
    <RemoteRootView
      receiver={receiver}
      root="r1"
      plugin="Watcher"
      environment={{ direction: 'ltr', locale: 'en' }}
    />,
  );
  act(() => frame.send({ type: 'hello', hello: hostHello() }));
  act(() =>
    frame.send(
      mutate(
        'r1',
        insert(
          ROOT,
          element('frame', tagOf('Frame'), { title: 'Docs', src, height: 200 }),
        ),
      ),
    ),
  );
}

afterEach(() => document.body.replaceChildren());

describe('a Frame', () => {
  it('shows a page of the plugin under a bar naming it, in an iframe that is sandboxed to scripts', () => {
    framed('assets/docs/index.html');

    const section = screen.getByRole('region', { name: 'Docs' });
    const [bar, page] = Array.from(section.children);
    expect(bar.textContent).toBe('From Watcher');
    expect(page.tagName).toBe('IFRAME');
    expect(page.getAttribute('sandbox')).toBe('allow-scripts');
    expect(page.getAttribute('src')).toBe(
      `hestia-plugin://localhost/watcher/${digest}/assets/docs/index.html`,
    );
    expect(page.getAttribute('title')).toBe('Docs');
  });

  it.each([
    'assets/../ui/index.js',
    'assets/../assets/x.html',
    '../assets/x.html',
    'assets/x.js',
    'assets//x.html',
    '/assets/x.html',
    'ui/x.html',
    'https://evil.example/x.html',
    'assets/x.html?y=1',
    'assets/.hidden/../x.html',
  ])('draws no page for %s', (src) => {
    framed(src);

    expect(document.querySelector('iframe')).toBeNull();
    expect(screen.getByRole('alert').textContent).toContain('Watcher');
  });
});

describe('the bridge of a Frame page', () => {
  function loaded() {
    const daemon = fakePluginDaemon();
    const iframe = document.createElement('iframe');
    document.body.append(iframe);
    const posted = vi.spyOn(iframe.contentWindow as Window, 'postMessage');
    const leave = joinPage(iframe, 'watcher', daemon);
    return { daemon, iframe, posted, leave };
  }

  const portOf = (posted: ReturnType<typeof loaded>['posted']) => {
    const [init, target, transfer] = posted.mock.calls[0] as unknown as [
      unknown,
      string,
      MessagePort[],
    ];
    expect(init).toEqual({ type: 'init' });
    expect(target).toBe('*');
    return transfer[0];
  };

  it('answers the page as the plugin, once, and refuses what it cannot see the user do', async () => {
    const { daemon, iframe, posted, leave } = loaded();
    expect(posted).not.toHaveBeenCalled();

    iframe.dispatchEvent(new Event('load'));
    const port = portOf(posted);
    const heard: unknown[] = [];
    port.onmessage = ({ data }) => heard.push(data);

    port.postMessage({
      type: 'call',
      call: 1,
      interface: 'hestia:servers/server-read',
      function: 'list',
      args: [],
    });
    port.postMessage({ type: 'navigate', call: 2, path: '/' });
    port.postMessage({
      type: 'request',
      call: 3,
      root: 'r1',
      name: 'x',
      args: {},
    });
    await vi.waitFor(() => expect(heard).toHaveLength(3));

    expect(daemon.calls).toEqual([
      ['watcher', 'hestia:servers/server-read', 'list', []],
    ]);
    expect(heard).toContainEqual({
      type: 'reply',
      call: 1,
      ok: true,
      value: ['listed'],
    });
    expect(heard).toContainEqual({
      type: 'reply',
      call: 2,
      ok: false,
      error: { tag: 'denied' },
    });
    expect(heard).toContainEqual({
      type: 'reply',
      call: 3,
      ok: false,
      error: { tag: 'invalid', val: 'the view is not shown' },
    });
    expect(daemon.requests).toEqual([]);

    iframe.dispatchEvent(new Event('load'));
    expect(posted).toHaveBeenCalledTimes(1);
    leave();
  });

  it('ends its subscriptions with the page', async () => {
    const { daemon, iframe, posted, leave } = loaded();
    iframe.dispatchEvent(new Event('load'));
    const port = portOf(posted);
    const heard: unknown[] = [];
    port.onmessage = ({ data }) => heard.push(data);
    port.postMessage({
      type: 'subscribe',
      sub: 1,
      interface: 'hestia:servers/on-server-changed',
    });
    await vi.waitFor(() => expect(daemon.subscribed).toHaveLength(1));
    await vi.waitFor(() => {
      daemon.push({ subscription: 'sub-1', plugin: 'watcher', event: 7 });
      expect(heard).toContainEqual({ type: 'event', sub: 1, event: 7 });
    });

    leave();
    await vi.waitFor(() => expect(daemon.unsubscribed).toEqual(['sub-1']));
  });
});
