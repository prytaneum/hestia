import { hostHello } from '@hestia/ui/host';
import { describe, expect, it, vi } from 'vitest';
import { Receiver } from '@/features/plugins/receiver';
import { fakeFrame } from '../../../support/frame';
import { fakePluginDaemon } from '../../../support/plugin-daemon';

const served = hostHello({ 'hestia:servers': '0.1.0' });
const built = { ui: '0.1.0', packages: { 'hestia:kernel': '0.1.0' } };

function module(hello: unknown = served) {
  const frame = fakeFrame();
  const daemon = fakePluginDaemon();
  const receiver = new Receiver(frame, 'Watcher', served, daemon);
  const send = (message: unknown) => frame.send(message);
  if (hello !== null) send({ type: 'hello', hello });
  const replies = () => frame.posted.filter((m) => m.type === 'reply');
  const settled = () => vi.waitFor(() => expect(replies().length).toBeGreaterThan(0));
  return { frame, daemon, receiver, send, replies, settled };
}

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

  it('asks about the entry of the view the host drew, never one a message names', async () => {
    const { daemon, send, receiver, replies } = module();
    receiver.mount('r1', 'page', 'home', { kind: 'server', id: 'srv-1' });
    receiver.mount('r2', 'widget', 'card', null);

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
    send({ type: 'request', call: 3, root: 'not-mine', name: 'list', args: {} });
    send({ type: 'request', call: 4, root: null, name: 'list', args: {} });
    await vi.waitFor(() => expect(replies()).toHaveLength(4));

    expect(daemon.requests).toEqual([
      ['Watcher', 'srv-1', 'list', '{"a":1}'],
      ['Watcher', null, 'list', '{}'],
      ['Watcher', null, 'list', '{}'],
      ['Watcher', null, 'list', '{}'],
    ]);
    expect(replies()[0]).toMatchObject({ ok: true, value: { answer: 1 } });

    send({ type: 'run', call: 5, command: 'say', args: { text: 'hi' } });
    await vi.waitFor(() => expect(replies()).toHaveLength(5));
    expect(daemon.runs).toEqual([['Watcher', 'say', '{"text":"hi"}']]);
    expect(replies()[4]).toMatchObject({ call: 5, ok: true, value: null });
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
