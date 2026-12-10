import { expect, it, vi } from 'vitest';
import {
  bootstrap,
  decodeEntry,
  type WorkerHandle,
} from '../../src/frame/bootstrap';
import { connectWorker, type WorkerHandlers } from '../../src/host';
import { definePlugin } from '../../src/module/plugin';
import { serve } from '../../src/module/runtime';
import type { FromFrame, ToFrame } from '../../src/shared/protocol';
import { environment, until } from '../support';

type Listener = Parameters<
  Parameters<typeof bootstrap>[0]['window']['addEventListener']
>[1];

function frame() {
  const parent = {};
  let listeners: Listener[] = [];
  const spawned: { terminated: boolean; fail(message: string): void }[] = [];
  const plugin = definePlugin({ pages: { home: () => null } });
  bootstrap({
    window: {
      parent,
      addEventListener: (_, listener) => void listeners.push(listener),
      removeEventListener: (_, listener) => {
        listeners = listeners.filter((known) => known !== listener);
      },
    },
    entry: 'the entry source',
    spawn(source, onError) {
      expect(source).toBe('the entry source');
      let deliver: Listener = () => {};
      serve(plugin, {
        console: { ...console },
        addEventListener: (_, listener) => {
          deliver = listener as unknown as Listener;
        },
      });
      const worker = { terminated: false, fail: onError };
      spawned.push(worker);
      const handle: WorkerHandle = {
        postMessage: (data, ports) =>
          deliver({ data, source: null, ports: ports as MessagePort[] }),
        terminate: () => {
          worker.terminated = true;
        },
      };
      return handle;
    },
  });
  const init = (source: unknown, port: MessagePort) =>
    listeners.forEach((listener) => {
      listener({ data: { type: 'init' }, source, ports: [port] });
    });
  return { parent, spawned, init, listening: () => listeners.length };
}

it('hands the host a worker it can start, restart, hear from and terminate', async () => {
  const { parent, spawned, init, listening } = frame();

  const ignored = new MessageChannel();
  init({}, ignored.port2);
  expect(listening()).toBe(1);
  ignored.port1.postMessage({ type: 'start', environment } satisfies ToFrame, [
    new MessageChannel().port1,
  ]);

  const control = new MessageChannel();
  init(parent, control.port2);
  expect(listening()).toBe(0);

  const crashes: string[] = [];
  control.port1.onmessage = ({ data }: MessageEvent<FromFrame>) =>
    crashes.push(data.message);

  const start = async () => {
    const bridge = new MessageChannel();
    const hellos: unknown[] = [];
    const handlers = {
      hello: (hello: unknown) => hellos.push(hello),
      pong: vi.fn(),
    } as unknown as WorkerHandlers;
    const link = connectWorker(bridge.port1, handlers);
    control.port1.postMessage(
      { type: 'start', environment } satisfies ToFrame,
      [bridge.port2],
    );
    await until(() => expect(hellos).toHaveLength(1));
    link.ping();
    await until(() => expect(handlers.pong).toHaveBeenCalledTimes(1));
    return link;
  };

  const first = await start();
  expect(spawned).toHaveLength(1);

  const second = await start();
  expect(spawned).toHaveLength(2);
  expect(spawned[0].terminated).toBe(true);
  expect(spawned[1].terminated).toBe(false);

  spawned[1].fail('the module threw');
  await until(() => expect(crashes).toEqual(['the module threw']));

  control.port1.postMessage({ type: 'terminate' } satisfies ToFrame);
  await until(() => expect(spawned[1].terminated).toBe(true));

  first.close();
  second.close();
  control.port1.close();
  ignored.port1.close();
});

it('reads back an entry byte for byte, whatever it holds', () => {
  const source = 'a = /<!--/u; b = String.raw`</script`; c = "\0é€😀";';
  const bytes = new TextEncoder().encode(source);
  expect(decodeEntry(btoa(String.fromCharCode(...bytes)))).toBe(source);
});
