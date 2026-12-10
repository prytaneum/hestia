import { expect, it, vi } from 'vitest';
import { connectWorker, hostHello, type WorkerHandlers } from '../../src/host';
import { until } from '../support';

const element = (id: string, children: unknown[] = []) => ({
  id,
  type: 1,
  element: 'hestia-text',
  children,
});

const nested = (depth: number) => {
  let node = element('leaf');
  for (let i = 0; i < depth; i++) node = element(`n${i}`, [node]);
  return node;
};

it('forwards only what this link asked for and well-formed, and drops the rest', async () => {
  const { port1, port2 } = new MessageChannel();
  const handlers = {
    hello: vi.fn(),
    mutate: vi.fn(),
    call: vi.fn(),
    request: vi.fn(),
    run: vi.fn(),
    navigate: vi.fn(),
    fetch: vi.fn(),
    subscribe: vi.fn(),
    failed: vi.fn(),
    done: vi.fn(),
    pong: vi.fn(),
  } satisfies WorkerHandlers;
  const link = connectWorker(port1, handlers);
  const insert = (root: string, node: unknown) => ({
    type: 'mutate',
    root,
    records: [[0, '~', node, 0]],
  });

  link.render('mine', 'page', 'home', null);
  link.action(7, 'start', null);

  const hello = { type: 'hello', hello: hostHello() };
  for (const message of [
    insert('mine', element('before-hello')),
    hello,
    { ...hello, hello: { ui: '9.9.9', packages: {} } },
    insert('mine', element('ok')),
    insert('other-plugins-root', element('a')),
    { type: 'failed', root: 'other-plugins-root', reason: 'x' },
    { type: 'done', call: 42 },
    { type: 'done', call: 7 },
    { type: 'done', call: 7 },
    { type: 'mutate', root: 'mine', records: [[0, '~', { type: 1 }, 0]] },
    { type: 'mutate', root: 'mine', records: [[9, '~']] },
    { type: 'mutate', root: 'mine', records: [[3, 'a', 'click', 'x', 3]] },
    insert('mine', nested(10)),
    insert('mine', nested(200)),
    { type: 'unknown' },
    'text',
    null,
    { type: 'pong' },
  ]) {
    port2.postMessage(message);
  }
  await until(() => expect(handlers.pong).toHaveBeenCalledTimes(1));

  expect(handlers.hello).toHaveBeenCalledTimes(1);
  expect(handlers.hello).toHaveBeenCalledWith(hello.hello, { ok: true });
  expect(handlers.mutate.mock.calls.map(([root]) => root)).toEqual([
    'mine',
    'mine',
  ]);
  expect(handlers.failed).not.toHaveBeenCalled();
  expect(handlers.done.mock.calls).toEqual([[7, undefined]]);

  link.unmount('mine');
  port2.postMessage(insert('mine', element('late')));
  port2.postMessage({ type: 'pong' });
  await until(() => expect(handlers.pong).toHaveBeenCalledTimes(2));
  expect(handlers.mutate).toHaveBeenCalledTimes(2);
  link.close();
});
