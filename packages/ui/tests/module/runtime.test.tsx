import { RemoteReceiver } from '@remote-dom/core/receivers';
import { useState } from 'react';
import { expect, it, vi } from 'vitest';
import {
  HestiaError,
  fetch as hestiaFetch,
  Page,
  request,
  run as runCommand,
  Table,
  Text,
  t,
  useContext,
  useRequest,
} from '../../src';
import { connectWorker, type WorkerHandlers } from '../../src/host';
import type { Plugin } from '../../src/module/plugin';
import { run } from '../../src/module/runtime';
import type { Entry, Fetched, Hello } from '../../src/shared/protocol';
import { environment, until } from '../support';
import { size } from '../wire/generated/shapes/calls';
import { onSampleChanged } from '../wire/generated/shapes/on-sample-changed';

type Node = {
  type: number;
  data?: string;
  element?: string;
  children?: Node[];
};

const textOf = (node: Node): string =>
  node.type === 3
    ? (node.data ?? '')
    : (node.children ?? []).map(textOf).join('');

function find(node: Node, element: string): RemoteElementNode | undefined {
  if (node.element === element) return node as RemoteElementNode;
  for (const child of node.children ?? []) {
    const found = find(child, element);
    if (found) return found;
  }
}

interface RemoteElementNode extends Node {
  properties: Record<string, unknown>;
  eventListeners: Record<string, (detail: unknown) => void>;
}

function harness(plugin: Plugin, overrides: Partial<WorkerHandlers> = {}) {
  const { port1: hostPort, port2: workerPort } = new MessageChannel();
  const receivers = new Map<string, RemoteReceiver>();
  const hellos: Hello[] = [];
  const failures: string[] = [];
  const done: { call: number; error?: string }[] = [];
  let pongs = 0;
  const handlers: WorkerHandlers = {
    hello: (hello) => hellos.push(hello),
    mutate(root, records) {
      const receiver = receivers.get(root) ?? new RemoteReceiver();
      receivers.set(root, receiver);
      receiver.connection.mutate(records);
    },
    call: vi.fn(async () => undefined),
    request: vi.fn(async () => undefined),
    run: vi.fn(async () => undefined),
    navigate: vi.fn(async () => undefined),
    fetch: vi.fn(async () => undefined),
    subscribe: vi.fn(() => () => {}),
    failed: (_, reason) => failures.push(reason),
    done: (call, error) => done.push({ call, error }),
    pong: () => pongs++,
    ...overrides,
  };
  const link = connectWorker(hostPort, handlers);
  const stop = run(plugin, workerPort, environment);
  return {
    link,
    handlers,
    hellos,
    failures,
    done,
    pongs: () => pongs,
    root: (id: string) => receivers.get(id)?.root as unknown as Node,
    end() {
      stop();
      link.close();
    },
  };
}

const entry: Entry = { kind: 'server', id: 'smp' };

const pressed: string[] = [];

function Servers() {
  const [last, setLast] = useState('none');
  const context = useContext();
  return (
    <Page title={t('page.title')}>
      <Table
        label="Servers"
        rows={[{ id: 'smp' }]}
        rowKey="id"
        columns={[{ key: 'id' }]}
        rowActions={[{ id: 'start', label: 'Start' }]}
        onRowAction={({ action, key }) => {
          pressed.push(`${action}:${key}`);
          setLast(key);
        }}
      />
      <Text>{`${context.entry?.id}:${last}`}</Text>
    </Page>
  );
}

function Count() {
  return (
    <Text>{`${t('servers', { count: 1 })}|${t('servers', { count: 2 })}|${t('only.default')}|${t('absent')}`}</Text>
  );
}

it('says hello with the versions table and draws a page the host can press', async () => {
  const host = harness({ pages: { servers: Servers } });
  await until(() => expect(host.hellos).toHaveLength(1));
  expect(host.hellos[0]).toEqual({
    ui: '0.1.0',
    packages: { 'hestia:kernel': '0.1.0' },
  });

  host.link.render('a', 'page', 'servers', entry);
  await until(() => expect(find(host.root('a'), 'hestia-table')).toBeDefined());
  const page = find(host.root('a'), 'hestia-page');
  expect(page?.properties.title).toBe('Servers');
  const table = find(host.root('a'), 'hestia-table');
  expect(table?.properties).toMatchObject({
    rowKey: 'id',
    rows: [{ id: 'smp' }],
  });
  expect(textOf(host.root('a'))).toBe('smp:none');

  table?.eventListeners.rowAction({ action: 'start', key: 'smp' });
  await until(() => expect(textOf(host.root('a'))).toBe('smp:smp'));
  expect(pressed).toEqual(['start:smp']);

  host.link.render('b', 'page', 'missing', null);
  await until(() => expect(host.failures).toHaveLength(1));
  host.end();
});

it('translates with plurals, follows a locale change and answers pings', async () => {
  const host = harness({ widgets: { count: Count } });
  host.link.render('w', 'widget', 'count', null);
  await until(() =>
    expect(textOf(host.root('w'))).toBe(
      '1 server|2 servers|from the default|absent',
    ),
  );

  host.link.environment({
    ...environment,
    locale: 'pl',
    direction: 'ltr',
    messages: {
      'servers.one': '{count} serwer',
      'servers.other': '{count} serwerow',
    },
  });
  await until(() =>
    expect(textOf(host.root('w'))).toBe(
      '1 serwer|2 serwerow|from the default|absent',
    ),
  );

  host.link.ping();
  await until(() => expect(host.pongs()).toBe(1));
  host.end();
});

it('turns a call into a typed result or a thrown HestiaError and delivers topic events', async () => {
  const stopped = vi.fn();
  let deliver: (event: unknown) => void = () => {};
  const call = vi
    .fn<WorkerHandlers['call']>()
    .mockResolvedValueOnce('9007199254740993')
    .mockRejectedValueOnce({ tag: 'denied', val: 'servers:read' })
    .mockRejectedValueOnce(new Error('secret detail'));
  const host = harness(
    {},
    {
      call,
      subscribe: vi.fn((_, handler) => {
        deliver = handler;
        return stopped;
      }),
    },
  );

  await expect(size(new Uint8Array([0, 1, 2, 255]))).resolves.toBe(
    9007199254740993n,
  );
  expect(call).toHaveBeenCalledWith('test:shapes/calls', 'size', ['AAEC/w==']);

  const denied = await size(new Uint8Array()).catch((e) => e);
  expect(denied).toBeInstanceOf(HestiaError);
  expect(denied).toMatchObject({ tag: 'denied', detail: 'servers:read' });

  const failed = await size(new Uint8Array()).catch((e) => e);
  expect(failed).toMatchObject({ tag: 'failed' });
  expect(String(failed)).not.toContain('secret');

  const events: unknown[] = [];
  const unsubscribe = onSampleChanged((event) => events.push(event));
  await until(() => expect(host.handlers.subscribe).toHaveBeenCalledTimes(1));
  deliver({ id: '9007199254740993' });
  await until(() => expect(events).toEqual([{ id: 9007199254740993n }]));
  unsubscribe();
  await until(() => expect(stopped).toHaveBeenCalledTimes(1));
  host.end();
});

let ask: ReturnType<typeof useRequest> | undefined;

function Asker() {
  ask = useRequest();
  return <Text>asker</Text>;
}

it('names the root of a view that asks, none for a plain request, and starts a command', async () => {
  const asked = vi.fn(async () => ({ answer: 1 }));
  const started = vi.fn(async () => undefined);
  const host = harness(
    { widgets: { asker: Asker } },
    { request: asked, run: started },
  );
  host.link.render('w1', 'widget', 'asker', entry);
  await until(() => expect(ask).toBeDefined());

  await expect(ask?.('list', { a: 1 })).resolves.toEqual({ answer: 1 });
  expect(asked).toHaveBeenLastCalledWith('w1', 'list', { a: 1 });
  await request('list');
  expect(asked).toHaveBeenLastCalledWith(null, 'list', {});
  await runCommand('say', { text: 'hi' });
  expect(started).toHaveBeenCalledWith('say', { text: 'hi' });
  host.end();
});

it('fetches through the host, follows a redirect as a request of its own and rejects a refusal', async () => {
  const answers: Fetched[] = [
    { status: 302, headers: [['location', '/b']], body: '' },
    { status: 200, headers: [['content-type', 'text/plain']], body: 'aGk=' },
    {
      status: 302,
      headers: [['location', 'https://other.example/c']],
      body: '',
    },
  ];
  const refusal = { tag: 'denied', val: 'network:connect' };
  const fetched = vi
    .fn<WorkerHandlers['fetch']>()
    .mockImplementationOnce(async () => answers[0])
    .mockImplementationOnce(async () => answers[1])
    .mockImplementationOnce(async () => answers[2])
    .mockImplementationOnce(async () => answers[1])
    .mockRejectedValueOnce(refusal);
  const host = harness({}, { fetch: fetched });

  const response = await hestiaFetch('https://cdn.example/a', {
    method: 'POST',
    body: 'x',
    headers: { authorization: 'token', 'content-type': 'text/plain' },
  });
  expect(response.status).toBe(200);
  await expect(response.text()).resolves.toBe('hi');
  expect(fetched.mock.calls.map(([sent]) => sent)).toEqual([
    {
      method: 'POST',
      url: 'https://cdn.example/a',
      headers: [
        ['authorization', 'token'],
        ['content-type', 'text/plain'],
      ],
      body: 'eA==',
    },
    {
      method: 'GET',
      url: 'https://cdn.example/b',
      headers: [['authorization', 'token']],
      body: '',
    },
  ]);

  await hestiaFetch('https://cdn.example/a', {
    headers: { authorization: 'token', accept: 'text/plain' },
  });
  expect(fetched.mock.calls.slice(2).map(([sent]) => sent)).toMatchObject([
    {
      url: 'https://cdn.example/a',
      headers: [
        ['accept', 'text/plain'],
        ['authorization', 'token'],
      ],
    },
    { url: 'https://other.example/c', headers: [['accept', 'text/plain']] },
  ]);

  const denied = await hestiaFetch('https://evil.example/').catch((e) => e);
  expect(denied).toBeInstanceOf(HestiaError);
  expect(denied).toMatchObject({ tag: 'denied', detail: 'network:connect' });
  host.end();
});

it('stops waiting for a fetch whose signal aborts, before it starts or while it runs', async () => {
  const fetched = vi
    .fn<WorkerHandlers['fetch']>()
    .mockImplementation(() => new Promise(() => {}));
  const host = harness({}, { fetch: fetched });

  const controller = new AbortController();
  const running = hestiaFetch('https://cdn.example/a', {
    signal: controller.signal,
  });
  await until(() => expect(fetched).toHaveBeenCalledTimes(1));
  controller.abort();
  await expect(running).rejects.toMatchObject({ name: 'AbortError' });

  await expect(
    hestiaFetch('https://cdn.example/a', { signal: AbortSignal.abort() }),
  ).rejects.toMatchObject({ name: 'AbortError' });
  expect(fetched).toHaveBeenCalledTimes(1);
  host.end();
});

it('runs an action and reports how it settled', async () => {
  const ran = vi.fn();
  const host = harness({
    actions: {
      start: async ({ entry }) => void ran(entry?.id),
      broken: () => {
        throw new Error('boom');
      },
    },
  });
  host.link.action(1, 'start', entry);
  host.link.action(2, 'broken', null);
  host.link.action(3, 'absent', null);
  await until(() => expect(host.done).toHaveLength(3));
  expect(ran).toHaveBeenCalledWith('smp');
  expect(host.done.sort((a, b) => a.call - b.call)).toEqual([
    { call: 1, error: undefined },
    { call: 2, error: 'boom' },
    { call: 3, error: 'no action named absent' },
  ]);
  host.end();
});
