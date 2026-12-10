import { createElement } from 'react';
import { expect, it } from 'vitest';
import { Button, fetch, navigate } from '../../src';
import { mockHost } from '../../src/tools/mock';
import { toBase64 } from '../../src/wire/codec';
import example from '../author/example';

const server = {
  id: 'smp',
  name: 'Survival',
  flavor: 'vanilla',
  gameVersion: '1.21',
  loaderVersion: null,
  edition: 'java',
  ready: true,
  gamePort: 25565,
  running: false,
};

it('runs the author example against a scripted host: calls answer, topics arrive, a press reaches the module', async () => {
  const calls: string[] = [];
  const mock = mockHost(example, {
    call(interfaceName, name) {
      calls.push(`${interfaceName}.${name}`);
      return name === 'list' ? [server] : undefined;
    },
  });
  const page = await mock.render('page', 'servers');
  await expect
    .poll(() => page.find('hestia-table')?.properties?.rows)
    .toEqual([server]);

  mock.emit('hestia:servers/on-server-changed', { server: 'smp' });
  page.fire('hestia-table', 'rowAction', { action: 'start', key: 'smp' });
  await expect
    .poll(() => calls)
    .toContain('hestia:servers/server-control.start');
  expect(mock.issues).toEqual([]);
  mock.end();
});

it('reports what the real host would refuse: a missing accessible name and an element off the list', async () => {
  const mock = mockHost({
    pages: {
      bad: () =>
        createElement(
          'hestia-stack',
          null,
          createElement('hestia-image', { src: 'x.png' }),
          createElement('script'),
        ),
    },
  });
  await mock.render('page', 'bad');
  expect(mock.issues).toEqual([
    expect.stringContaining('hestia-image.alt'),
    expect.stringContaining('script: not an allowed element'),
  ]);
  mock.end();
});

it('rejects a render the module answers with `failed` instead of hanging', async () => {
  const mock = mockHost({ pages: {} });
  await expect(mock.render('page', 'missing')).rejects.toThrow(
    'no page named missing',
  );
  mock.end();
});

it('holds navigate to a press and fetch to the host limits, as the real host does', async () => {
  const outcomes: Record<string, unknown> = {};
  const attempt = (name: string, work: () => Promise<unknown>) =>
    work().then(
      (value) => {
        outcomes[name] = value;
      },
      (failure: Error & { tag?: string }) => {
        outcomes[name] = failure.tag ?? failure.message;
      },
    );
  const post = (url: string, body: string) =>
    fetch(url, { method: 'POST', body }).then((response) => response.status);
  const mock = mockHost(
    {
      pages: {
        home: () =>
          createElement(Button, {
            label: 'Go',
            onPress: () => void attempt('pressed', () => navigate('/library')),
          }),
      },
      actions: {
        away: () => attempt('unpressed', () => navigate('/library')),
        fetches: async () => {
          await attempt('small', () => post('https://a.example/ok', 'x'));
          await attempt('big', () =>
            post('https://a.example/ok', 'x'.repeat(257 << 10)),
          );
          await attempt('odd', () => post('https://a.example/odd', ''));
        },
      },
    },
    {
      navigate: (path) => path === '/library',
      fetch: ({ url }) =>
        url.endsWith('/odd')
          ? { status: 200.5, headers: [], body: '' }
          : { status: 204, headers: [], body: toBase64(new Uint8Array()) },
    },
  );
  await mock.act('away');
  await mock.act('fetches');
  expect(outcomes).toEqual({
    unpressed: 'denied',
    small: 204,
    big: 'invalid',
    odd: 'failed',
  });
  expect(mock.navigations).toEqual([]);

  const page = await mock.render('page', 'home');
  await expect
    .poll(() => page.find('hestia-button')?.eventListeners?.press)
    .toBeTypeOf('function');
  page.fire('hestia-button', 'press');
  await expect.poll(() => mock.navigations).toEqual(['/library']);
  mock.end();
});
