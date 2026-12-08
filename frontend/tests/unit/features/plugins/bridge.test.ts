import { hostHello } from '@hestia/ui/host';
import { describe, expect, it, vi } from 'vitest';
import { HestiaError, type PluginInfo } from '@/api';
import { mayNavigate } from '@/features/plugins/lib';
import { Receiver } from '@/features/plugins/receiver';
import { fakeFrame } from '../../../support/frame';
import { fakePluginDaemon } from '../../../support/plugin-daemon';

const served = hostHello({ 'hestia:servers': '0.1.0' });
const built = { ui: '0.1.0', packages: { 'hestia:kernel': '0.1.0' } };

function module(
  hello: unknown = served,
  navigate?: (path: string) => boolean,
) {
  const frame = fakeFrame();
  const daemon = fakePluginDaemon();
  const receiver = new Receiver(frame, 'Watcher', served, daemon, navigate);
  const send = (message: unknown) => frame.send(message);
  if (hello !== null) send({ type: 'hello', hello });
  const replies = () => frame.posted.filter((m) => m.type === 'reply');
  const settled = () => vi.waitFor(() => expect(replies().length).toBeGreaterThan(0));
  return { frame, daemon, receiver, send, replies, settled };
}

const watcher: PluginInfo = {
  id: 'watcher',
  name: 'Watcher',
  kind: 'wasm',
  source: 'repository',
  version: '1.0.0',
  state: 'enabled',
  requires: [],
  commands: [],
  optional: [],
  hasIcon: false,
  hasReadme: false,
  entries: { all: false, ids: ['smp'] },
  contributes: {
    pages: [{ id: 'health', title: 'Health', slot: 'entry', kind: 'server' }],
    actions: [],
    widgets: [],
  },
};

describe('a module asking to navigate', () => {
  it('reaches its own pages, the library, settings and the entries in its scope, and nothing else', async () => {
    const went: string[] = [];
    const { send, replies, receiver } = module(served, (path) => {
      if (!mayNavigate(watcher, path)) return false;
      went.push(path);
      return true;
    });
    receiver.mount('r1', 'page', 'health', null);
    receiver.invoke(1, {});
    const allowed = [
      '/plugins/watcher/health',
      '/',
      '/settings',
      '/servers/smp',
      '/instances/smp?tab=logs',
      '/servers/smp?tab=plugin:watcher/health',
    ];
    const denied = [
      '/plugins/installed',
      '/plugins/installed/watcher',
      '/plugins/catalogue',
      '/plugins/updates',
      '/plugins/repositories',
      '/plugins/other/home',
      '/plugins/watcher/health/../../installed',
      '/servers/creative',
      '/servers/..',
      '/servers/smp?tab=plugin:other/health',
      '/servers/smp?tab=plugin:watcher/missing',
      '/accounts',
      '//evil.example',
      'https://evil.example',
    ];

    [...allowed, ...denied].forEach((path, call) =>
      send({ type: 'navigate', call, path }),
    );
    await vi.waitFor(() =>
      expect(replies()).toHaveLength(allowed.length + denied.length),
    );

    expect(went).toEqual(allowed);
    const refused = replies()
      .filter((reply) => !reply.ok)
      .map((reply) => reply.call);
    expect(refused).toEqual(denied.map((_, at) => allowed.length + at));
    expect(replies().find((reply) => !reply.ok)).toMatchObject({
      error: { tag: 'denied' },
    });
  });

  it.each([
    ['no visible root', false, false, false],
    ['a visible root but no press on it', true, false, false],
    ['a visible root and a press on it', true, true, true],
  ])('is honoured only with a press on a visible root: %s', async (_, shown, pressed, allowed) => {
    const { send, replies, receiver } = module(served, () => true);
    if (shown) receiver.mount('r1', 'page', 'health', null);
    if (pressed) receiver.invoke(1, {});
    send({ type: 'navigate', call: 0, path: '/' });
    await vi.waitFor(() => expect(replies()).toHaveLength(1));

    expect(replies()[0].ok).toBe(allowed);
    if (!allowed) {
      expect(replies()[0]).toMatchObject({ error: { tag: 'denied' } });
    }
  });
});

describe('a module reaching the daemon', () => {
  it('calls as the frame\'s plugin whatever a message names, and sees a refusal as a thrown error', async () => {
    const { daemon, send, frame, replies } = module();
    send({
      type: 'call',
      call: 1,
      interface: 'hestia:servers/server-read',
      function: 'list',
      args: [],
      plugin: 'someone-else',
      entry: 'srv-9',
    });
    await vi.waitFor(() => expect(replies()).toHaveLength(1));
    expect(daemon.calls).toEqual([
      ['Watcher', 'hestia:servers/server-read', 'list', []],
    ]);
    expect(replies()[0]).toEqual({
      type: 'reply',
      call: 1,
      ok: true,
      value: ['listed'],
    });

    daemon.answer = async () => ({
      value: null,
      error: { tag: 'denied', val: 'servers:read' },
    });
    send({ type: 'call', call: 2, interface: 'a/b', function: 'c', args: [] });
    daemon.answer = () => Promise.reject(new Error('socket path /home/me'));
    send({ type: 'call', call: 3, interface: 'a/b', function: 'c', args: [] });
    await vi.waitFor(() => expect(replies()).toHaveLength(3));
    expect(frame.posted.filter((m) => m.type === 'reply').slice(1)).toEqual([
      {
        type: 'reply',
        call: 2,
        ok: false,
        error: { tag: 'denied', val: 'servers:read' },
      },
      { type: 'reply', call: 3, ok: false, error: { tag: 'failed' } },
    ]);
  });

  it('asks about the entry of the view the host drew for the root named, never one a message names', async () => {
    const { daemon, send, receiver, replies } = module();
    receiver.mount('r1', 'page', 'home', { kind: 'server', id: 'srv-1' });
    receiver.mount('r2', 'page', 'home', { kind: 'server', id: 'srv-2' });
    receiver.mount('r3', 'widget', 'card', null);

    send({
      type: 'request',
      call: 1,
      root: 'r1',
      name: 'list',
      args: { a: 1 },
      entry: 'srv-9',
      plugin: 'someone-else',
    });
    send({ type: 'request', call: 2, root: 'r2', name: 'list', args: {} });
    send({ type: 'request', call: 3, root: 'r3', name: 'list', args: {} });
    send({ type: 'request', call: 4, root: null, name: 'list', args: {} });
    send({ type: 'request', call: 5, root: 'srv-9', name: 'list', args: {} });
    await vi.waitFor(() => expect(replies()).toHaveLength(5));

    expect(daemon.requests).toEqual([
      ['Watcher', 'srv-1', 'list', '{"a":1}'],
      ['Watcher', 'srv-2', 'list', '{}'],
      ['Watcher', null, 'list', '{}'],
      ['Watcher', null, 'list', '{}'],
    ]);
    const reply = (call: number) => replies().find((r) => r.call === call);
    expect(reply(1)).toMatchObject({ ok: true, value: { answer: 1 } });
    expect(reply(5)).toMatchObject({ ok: false, error: { tag: 'invalid' } });

    send({ type: 'run', call: 6, command: 'say', args: { text: 'hi' } });
    await vi.waitFor(() => expect(replies()).toHaveLength(6));
    expect(daemon.runs).toEqual([['Watcher', 'say', '{"text":"hi"}']]);
    expect(reply(6)).toMatchObject({ ok: true, value: null });

    send({ type: 'console', level: 'warn', text: 'slow', plugin: 'someone-else' });
    await vi.waitFor(() => expect(daemon.consoles).toHaveLength(1));
    expect(daemon.consoles).toEqual([['Watcher', 'warn', 'slow']]);
  });

  it('fetches as the frame\'s plugin whatever the message names, and drops a malformed fetch', async () => {
    const { daemon, send, replies } = module();
    const request = { method: 'GET', url: 'https://cdn.example/a', headers: [['accept', '*/*']], body: '' };
    send({ type: 'fetch', call: 1, request: { ...request, plugin: 'someone-else' } });
    send({ type: 'fetch', call: 2, request: { ...request, headers: [['accept']] } });
    await vi.waitFor(() => expect(replies()).toHaveLength(1));
    expect(daemon.fetches.map(([plugin]) => plugin)).toEqual(['Watcher']);
    expect(replies()[0]).toMatchObject({ call: 1, ok: true, value: { status: 200 } });
  });

  it('shows the module the case the daemon refused with, whichever channel said it', async () => {
    const { daemon, send, replies } = module();
    const refusals: [HestiaError, unknown][] = [
      [
        new HestiaError('x', 'x', { kind: 'plugin_disabled', plugin: 'Watcher' }),
        { tag: 'denied', val: 'Watcher' },
      ],
      [
        new HestiaError('x', 'x', {
          kind: 'unsupported_operation',
          reason: 'plugin_has_no_component',
        }),
        { tag: 'unsupported' },
      ],
      [
        new HestiaError('x', 'x', { kind: 'plugin_busy', plugin: 'Watcher' }),
        { tag: 'busy' },
      ],
      [new HestiaError('x', 'x'), { tag: 'failed' }],
    ];
    for (const [call, [error]] of refusals.entries()) {
      daemon.run = () => Promise.reject(error);
      send({ type: 'run', call, command: 'say', args: {} });
    }
    await vi.waitFor(() => expect(replies()).toHaveLength(refusals.length));
    expect(replies().map((reply) => !reply.ok && reply.error)).toEqual(
      refusals.map(([, fault]) => fault),
    );
  });

  it('asks nothing of the daemon before its hello is accepted or after it is refused', async () => {
    const early = module(null);
    early.send({ type: 'call', call: 1, interface: 'a/b', function: 'c', args: [] });
    early.send({ type: 'subscribe', sub: 1, interface: 'a/on-b' });
    const refused = module({ ui: '0.1.0', packages: { 'hestia:content': '0.1.0' } });
    refused.send({ type: 'call', call: 1, interface: 'a/b', function: 'c', args: [] });
    await Promise.resolve();
    for (const { daemon, receiver } of [early, refused]) {
      expect(daemon.calls).toEqual([]);
      expect(daemon.subscribed).toEqual([]);
      receiver.close();
    }
    expect(refused.receiver.refused).toBe(true);
  });

  it('judges the hello against the packages the daemon serves, not the module\'s own', () => {
    const accepted = module({ ...built, packages: { ...built.packages, 'hestia:servers': '0.1.0' } });
    const refused = module({ ...built, packages: { ...built.packages, 'hestia:content': '0.1.0' } });
    expect(accepted.receiver.refused).toBe(false);
    expect(refused.receiver.refused).toBe(true);
  });
});

describe('a module subscribing to a topic', () => {
  const topic = 'hestia:servers/on-server-changed';

  it('hears only its own subscription of its own plugin, on the frame\'s port, until it unsubscribes', async () => {
    const { daemon, send, frame, receiver } = module();
    send({ type: 'subscribe', sub: 7, interface: topic });
    send({ type: 'subscribe', sub: 8, interface: topic });
    await vi.waitFor(() => expect(daemon.subscribed).toHaveLength(2));
    await Promise.resolve();

    daemon.push({ subscription: 'sub-1', event: { server: 'alpha' } });
    daemon.push({ subscription: 'sub-1', plugin: 'someone-else', event: 'no' });
    daemon.push({ subscription: 'sub-99', event: 'no' });
    expect(frame.posted.filter((m) => m.type === 'event')).toEqual([
      { type: 'event', sub: 7, event: { server: 'alpha' } },
    ]);

    send({ type: 'unsubscribe', sub: 7 });
    expect(daemon.unsubscribed).toEqual(['sub-1']);
    daemon.push({ subscription: 'sub-1', event: 'late' });
    expect(frame.posted.filter((m) => m.type === 'event')).toHaveLength(1);

    receiver.close();
    expect(daemon.unsubscribed).toEqual(['sub-1', 'sub-2']);
  });

  it('owes a replaced worker nothing: its late reply is dropped, its subscriptions end and its successor starts clean', async () => {
    const { daemon, send, frame, receiver, replies } = module();
    let finish: (reply: { value: unknown }) => void = () => {};
    daemon.answer = () => new Promise((resolve) => (finish = resolve));
    send({ type: 'call', call: 0, interface: 'a/b', function: 'c', args: [] });
    send({ type: 'subscribe', sub: 0, interface: topic });
    await vi.waitFor(() => expect(daemon.subscribed).toHaveLength(1));
    await Promise.resolve();

    receiver.remount();
    expect(daemon.unsubscribed).toEqual(['sub-1']);
    finish({ value: 'stale' });
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(replies()).toEqual([]);

    send({ type: 'call', call: 1, interface: 'a/b', function: 'c', args: [] });
    send({ type: 'subscribe', sub: 0, interface: topic });
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(daemon.calls).toHaveLength(1);
    expect(daemon.subscribed).toHaveLength(1);

    send({ type: 'hello', hello: served });
    send({ type: 'subscribe', sub: 0, interface: topic });
    await vi.waitFor(() => expect(daemon.subscribed).toHaveLength(2));
    await Promise.resolve();
    daemon.push({ subscription: 'sub-1', event: 'old' });
    daemon.push({ subscription: 'sub-2', event: 'new' });
    expect(frame.posted.filter((m) => m.type === 'event')).toEqual([
      { type: 'event', sub: 0, event: 'new' },
    ]);
  });

  it('subscribes again, under new ids, when the daemon connection comes back', async () => {
    const { daemon, send, frame } = module();
    send({ type: 'subscribe', sub: 7, interface: topic });
    await vi.waitFor(() => expect(daemon.subscribed).toHaveLength(1));
    await Promise.resolve();

    daemon.reconnect();
    await vi.waitFor(() => expect(daemon.subscribed).toHaveLength(2));
    await Promise.resolve();
    daemon.push({ subscription: 'sub-1', event: 'stale' });
    daemon.push({ subscription: 'sub-2', event: 'fresh' });
    expect(frame.posted.filter((m) => m.type === 'event')).toEqual([
      { type: 'event', sub: 7, event: 'fresh' },
    ]);
  });
});
