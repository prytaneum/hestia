import { createElement } from 'react';
import { expect, it } from 'vitest';
import { mockHost } from '../src/mock';
import example from './author/example';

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
