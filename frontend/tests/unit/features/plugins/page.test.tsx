import { hostHello, tagOf } from '@hestia/ui/host';
import { act, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { joinPage } from '@/features/plugins/frame/document';
import type { Served } from '@/features/plugins/frame/frame';
import { Receiver, RemoteRootView } from '@/features/plugins/receiver';
import {
  element,
  fakeFrame,
  insert,
  mutate,
  ROOT,
} from '../../../support/frame';
import {
  type FakePluginDaemon,
  fakePluginDaemon,
} from '../../../support/plugin-daemon';

vi.mock('@tauri-apps/api/core', () => ({
  convertFileSrc: (path: string, scheme: string) =>
    `${scheme}://localhost/${path}`,
}));

const digest = 'ab'.repeat(32);
const PORT_FROM_HOST = { type: 'init' };

function framed(src: string, served: Served = { frame: true, pages: [src] }) {
  const frame = fakeFrame();
  frame.start('watcher', digest);
  const daemon = fakePluginDaemon();
  const receiver = new Receiver(
    frame,
    'watcher',
    hostHello(),
    daemon,
    () => false,
    () => served,
  );
  receiver.mount('r1', 'page', 'home', null);
  const view = render(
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
  return { receiver, daemon, view };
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

  const unshowable = [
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
  ];
  const notices: [string, string, Served, string][] = [
    ['a plugin without ui:frame', 'assets/x.html', { frame: false, pages: [] }, 'no permission'],
    [
      'a page the package does not hold',
      'assets/y.html',
      { frame: true, pages: ['assets/x.html'] },
      'cannot show',
    ],
    ...unshowable.map(
      (src): [string, string, Served, string] => [
        src,
        src,
        { frame: true, pages: [src] },
        'cannot show',
      ],
    ),
  ];

  it.each(notices)('draws a notice, not a blank page, for %s', (_, src, served, words) => {
    framed(src, served);

    expect(document.querySelector('iframe')).toBeNull();
    const notice = screen.getByRole('alert').textContent;
    expect(notice).toContain('Watcher');
    expect(notice).toContain(words);
  });
});

describe('the bridge of a Frame page', () => {
  function loaded(ours = hostHello(), onRefused = () => {}) {
    const daemon = fakePluginDaemon();
    const iframe = document.createElement('iframe');
    document.body.append(iframe);
    const posted = vi.spyOn(iframe.contentWindow as Window, 'postMessage');
    const leave = joinPage(iframe, 'watcher', daemon, onRefused, ours);
    return { daemon, iframe, posted, leave };
  }

  const portOf = (posted: ReturnType<typeof loaded>['posted'], call = 0) => {
    const [init, target, transfer] = posted.mock.calls[call] as unknown as [
      unknown,
      string,
      MessagePort[],
    ];
    expect(init).toEqual(PORT_FROM_HOST);
    expect(target).toBe('*');
    return transfer[0];
  };

  const welcome = (port: MessagePort, hello: unknown = hostHello()) =>
    port.postMessage({ type: 'hello', hello });

  it('answers the page as the plugin, once, and refuses what it cannot see the user do', async () => {
    const { daemon, iframe, posted, leave } = loaded();
    expect(posted).not.toHaveBeenCalled();

    iframe.dispatchEvent(new Event('load'));
    const port = portOf(posted);
    const heard: unknown[] = [];
    port.onmessage = ({ data }) => heard.push(data);

    welcome(port);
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
    leave();
  });

  const callOf = (call: number, name: string) => ({
    type: 'call',
    call,
    interface: 'hestia:servers/server-read',
    function: name,
    args: [],
  });

  it('judges the page like a module: a call before its hello is ignored', async () => {
    const { daemon, iframe, posted, leave } = loaded();
    iframe.dispatchEvent(new Event('load'));
    const port = portOf(posted);
    const heard: unknown[] = [];
    port.onmessage = ({ data }) => heard.push(data);

    port.postMessage(callOf(1, 'early'));
    welcome(port);
    port.postMessage(callOf(2, 'late'));
    await vi.waitFor(() => expect(heard).toHaveLength(1));

    expect(daemon.calls).toEqual([
      ['watcher', 'hestia:servers/server-read', 'late', []],
    ]);
    leave();
  });

  it('refuses a page built for another version of the UI package', async () => {
    const refused = vi.fn();
    const { daemon, iframe, posted, leave } = loaded(hostHello(), refused);
    iframe.dispatchEvent(new Event('load'));
    const port = portOf(posted);

    port.postMessage(callOf(1, 'early'));
    welcome(port, { ...hostHello(), ui: '99.0.0' });
    await vi.waitFor(() => expect(refused).toHaveBeenCalledTimes(1));

    expect(daemon.calls).toEqual([]);
    leave();
  });

  async function subscribed(daemon: FakePluginDaemon, port: MessagePort) {
    port.postMessage({
      type: 'subscribe',
      sub: 1,
      interface: 'hestia:servers/on-server-changed',
    });
    await vi.waitFor(() => expect(daemon.subscribed).toHaveLength(1));
  }

  it('ends its subscriptions with the page, and with a page the iframe navigates to later', async () => {
    const { daemon, iframe, posted, leave } = loaded();
    iframe.dispatchEvent(new Event('load'));
    const port = portOf(posted);
    const heard: unknown[] = [];
    port.onmessage = ({ data }) => heard.push(data);
    welcome(port);
    await subscribed(daemon, port);
    await vi.waitFor(() => {
      daemon.push({ subscription: 'sub-1', plugin: 'watcher', event: 7 });
      expect(heard).toContainEqual({ type: 'event', sub: 1, event: 7 });
    });

    iframe.dispatchEvent(new Event('load'));
    await vi.waitFor(() => expect(daemon.unsubscribed).toEqual(['sub-1']));
    expect(posted).toHaveBeenCalledTimes(1);

    leave();
    expect(daemon.unsubscribed).toEqual(['sub-1']);
  });

  it.each([
    [
      'the user leaves the route',
      ({ view }: ReturnType<typeof framed>) => view.unmount(),
    ],
    [
      'the plugin is paused or fails',
      ({ receiver }: ReturnType<typeof framed>) =>
        receiver.abandon('paused'),
    ],
    [
      'the plugin is disabled',
      ({ receiver }: ReturnType<typeof framed>) => receiver.close(),
    ],
  ])('removes the iframe and ends its subscriptions when %s', async (_, end) => {
    const shown = framed('assets/docs/index.html');
    const iframe = document.querySelector('iframe') as HTMLIFrameElement;
    const posted = vi.spyOn(iframe.contentWindow as Window, 'postMessage');
    iframe.dispatchEvent(new Event('load'));
    const port = portOf(posted);
    welcome(port);
    await subscribed(shown.daemon, port);

    act(() => end(shown));

    expect(document.querySelector('iframe')).toBeNull();
    await vi.waitFor(() =>
      expect(shown.daemon.unsubscribed).toEqual(['sub-1']),
    );
  });
});
