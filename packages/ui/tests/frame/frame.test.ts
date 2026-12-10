import { expect, it } from 'vitest';
import { connect, type Page, request } from '../../src/frame';
import { HestiaError } from '../../src/shared/error';
import { until } from '../support';

it('joins the host on the first init from the embedding window and asks over its port', async () => {
  const parent = {};
  let listeners: Parameters<Page['addEventListener']>[1][] = [];
  const page: Page = {
    parent,
    addEventListener: (_, listener) => void listeners.push(listener),
    removeEventListener: (_, listener) => {
      listeners = listeners.filter((known) => known !== listener);
    },
  };
  const deliver = (source: unknown, ports: MessagePort[]) => {
    for (const listener of [...listeners]) {
      listener({ data: { type: 'init' }, source, ports });
    }
  };

  const channel = new MessageChannel();
  const asked: unknown[] = [];
  channel.port1.onmessage = ({ data }) => {
    asked.push(data);
    channel.port1.postMessage(
      data.name === 'ping'
        ? { type: 'reply', call: data.call, ok: true, value: { pong: true } }
        : {
            type: 'reply',
            call: data.call,
            ok: false,
            error: { tag: 'denied', val: 'ui:frame' },
          },
    );
  };

  let joined = false;
  const connecting = connect(page).then(() => {
    joined = true;
  });
  deliver({}, [channel.port2]);
  await Promise.resolve();
  expect(joined, 'an init from another window is ignored').toBe(false);

  deliver(parent, [channel.port2]);
  await connecting;
  expect(listeners).toHaveLength(0);

  expect(await request('ping', { n: 1 })).toEqual({ pong: true });
  await until(() => expect(asked).toHaveLength(1));
  expect(asked[0]).toMatchObject({
    type: 'request',
    root: null,
    name: 'ping',
    args: { n: 1 },
  });

  const denied = await request('nope').catch((error) => error);
  expect(denied).toBeInstanceOf(HestiaError);
  channel.port1.close();
});
