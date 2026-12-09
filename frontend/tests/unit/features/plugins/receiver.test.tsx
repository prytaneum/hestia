import { hostHello, tagOf } from '@hestia/ui/host';
import { act, render, screen, within } from '@testing-library/react';
import { userEvent } from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import {
  MAX_BATCH_BYTES,
  MAX_NODES,
  Receiver,
  RemoteRootView,
} from '@/features/plugins/receiver';
import {
  element,
  fakeFrame,
  insert,
  listen,
  mutate,
  remove,
  retext,
  ROOT,
  set,
  text,
} from '../../../support/frame';

vi.mock('@tauri-apps/api/core', () => ({
  convertFileSrc: (path: string, scheme: string) =>
    `${scheme}://localhost/${path}`,
}));

const environment = { direction: 'ltr', locale: 'en' } as const;

type Send = (message: unknown) => void;
type Draw = (root: string, ...records: unknown[]) => void;

function plugin(roots = ['r1'], hello: unknown = hostHello()) {
  const frame = fakeFrame();
  const receiver = new Receiver(frame, 'Watcher');
  const views = roots.map((root) => {
    receiver.mount(root, 'page', 'home', null);
    return render(
      <RemoteRootView
        receiver={receiver}
        root={root}
        plugin="Watcher"
        environment={environment}
      />,
    );
  });
  const send: Send = (message) => act(() => frame.send(message));
  if (hello !== null) send({ type: 'hello', hello });
  const draw: Draw = (root, ...records) =>
    send(mutate(root, ...records));
  return { frame, receiver, views, send, draw };
}

const button = (id: string, label: string, props = {}) =>
  element(id, tagOf('Button'), { label, ...props }, [], { press: 4 });

describe('the receiver', () => {
  it('draws allowlisted elements with the host components and returns their events to the plugin', async () => {
    const { frame, draw } = plugin();
    draw(
      'r1',
      insert(
        ROOT,
        element('page', tagOf('Page'), { title: 'Servers' }, [
          element(
            'table',
            tagOf('Table'),
            {
              label: 'Servers',
              rowKey: 'id',
              rows: [{ id: 'smp', name: 'SMP' }],
              columns: [{ key: 'name', label: 'Name' }],
              rowActions: [{ id: 'start', label: 'Start' }],
            },
            [],
            { rowAction: 7 },
          ),
          button('go', 'Go'),
        ]),
      ),
    );

    expect(screen.getByRole('heading', { name: 'Servers' })).toBeDefined();
    expect(screen.getByRole('cell', { name: 'SMP' })).toBeDefined();

    await userEvent.click(screen.getByRole('button', { name: 'Go' }));
    await userEvent.click(screen.getByRole('button', { name: 'Start: smp' }));
    expect(frame.posted).toContainEqual({ type: 'fn', id: 4, args: [{}] });
    expect(frame.posted).toContainEqual({
      type: 'fn',
      id: 7,
      args: [{ action: 'start', key: 'smp' }],
    });
  });

  it('drops what is off the allowlist or fails its schema and draws the rest', async () => {
    const { frame, draw, send } = plugin();
    send({ type: 'pong', extra: 1 });
    send('not a message');
    draw('someone-elses-root', insert(ROOT, text('x', 'stray')));
    draw(
      'r1',
      insert(ROOT, element('script', 'script', {}, [text('s', 'alert(1)')]), 0),
      insert(
        ROOT,
        element('text', tagOf('Text'), { onclick: 'x', style: 'x' }, [
          text('t', '<b>plain</b>'),
        ]),
        1,
      ),
      insert(
        ROOT,
        element('stack', tagOf('Stack'), { gap: 'huge' }, [
          element('nameless', tagOf('Image'), { src: 'a.png' }),
          button('go', 'Go'),
        ]),
        2,
      ),
      [3, 'go', 'class', 'big', 2],
      listen('go', 'click', 9),
    );

    expect(screen.queryByText('alert(1)')).toBeNull();
    expect(screen.getByText('<b>plain</b>')).toBeDefined();
    expect(screen.queryByRole('img')).toBeNull();
    expect(screen.queryByText('stray')).toBeNull();

    await userEvent.click(screen.getByRole('button', { name: 'Go' }));
    expect(
      frame.posted.filter((m) => m.type === 'fn').map((m) => m.id),
    ).toEqual([4]);
  });

  it('keeps the order the plugin counts in when it drops a node', () => {
    const { draw } = plugin();
    draw(
      'r1',
      insert(ROOT, text('a', 'first'), 0),
      insert(ROOT, element('bad', 'iframe'), 1),
      insert(ROOT, text('c', 'third'), 2),
      insert(ROOT, text('b', 'second'), 2),
      remove(ROOT, 1),
    );
    expect(screen.getByText(/first/).textContent).toBe('firstsecondthird');
  });

  const cyclic = () => {
    const row: Record<string, unknown> = {};
    row.self = row;
    return row;
  };
  const table = (rows: unknown[]) =>
    insert(
      ROOT,
      element('t', tagOf('Table'), { label: 'x', rowKey: 'id', columns: [], rows }),
    );

  it.each([
    [
      'too many nodes',
      (draw: Draw) =>
        draw(
          'r2',
          insert(
            ROOT,
            element(
              'p',
              tagOf('Stack'),
              {},
              Array.from({ length: MAX_NODES }, (_, i) => text(`t${i}`, 'x')),
            ),
          ),
        ),
      /drew more than Hestia allows/,
    ],
    [
      'a batch over the byte limit',
      (draw: Draw) =>
        draw('r2', insert(ROOT, text('big', 'x'.repeat(MAX_BATCH_BYTES + 1)))),
      /drew more than Hestia allows/,
    ],
    [
      'a value JSON cannot carry',
      (draw: Draw) => draw('r2', table([{ id: 1n }])),
      /drew more than Hestia allows/,
    ],
    [
      'a value of a kind JSON cannot carry',
      (draw: Draw) =>
        draw('r2', table([{ id: new ArrayBuffer(1024) }, { id: new Map() }])),
      /drew more than Hestia allows/,
    ],
    [
      'a value that refers to itself',
      (draw: Draw) => draw('r2', table([cyclic()])),
      /drew more than Hestia allows/,
    ],
    [
      'a module that fails on its own',
      (_: Draw, send: Send) =>
        send({ type: 'failed', root: 'r2', reason: 'boom' }),
      /stopped working/,
    ],
  ])(
    'unmounts only the root that breaks a limit or fails: %s',
    (_, breach, notice) => {
      const { frame, draw, send } = plugin(['r1', 'r2']);
      draw('r1', insert(ROOT, text('a', 'still here')));
      draw('r2', insert(ROOT, text('a', 'about to go')));
      breach(draw, send);

      expect(frame.posted).toContainEqual({ type: 'unmount', root: 'r2' });
      expect(frame.posted).not.toContainEqual({ type: 'unmount', root: 'r1' });
      expect(screen.getByText('still here')).toBeDefined();
      expect(screen.queryByText('about to go')).toBeNull();
      expect(screen.getByRole('alert').textContent).toMatch(notice);

      draw('r2', insert(ROOT, text('b', 'late')));
      expect(screen.queryByText('late')).toBeNull();
    },
  );

  it('draws nothing from a module that sends its tree before it greets', () => {
    const { draw, receiver, send } = plugin(['r1'], null);
    draw('r1', insert(ROOT, text('a', 'too early')));
    send({ type: 'failed', root: 'r1', reason: 'x' });
    expect(screen.queryByText('too early')).toBeNull();
    expect(receiver.root('r1')?.failure).toBeUndefined();
  });

  it('keeps what the user typed while the plugin echoes older input', async () => {
    const { draw } = plugin();
    draw(
      'r1',
      insert(
        ROOT,
        element('in', tagOf('Input'), { label: 'Name', value: 'a' }, [], {
          input: 6,
        }),
      ),
    );
    const field = screen.getByRole('textbox', { name: 'Name' });
    await userEvent.type(field, 'bc');
    expect((field as HTMLInputElement).value).toBe('abc');

    draw('r1', set('in', 'value', 'ab'));
    expect((field as HTMLInputElement).value).toBe('abc');
    draw('r1', set('in', 'value', 'abc'));
    expect((field as HTMLInputElement).value).toBe('abc');
    draw('r1', set('in', 'value', 'reset by the plugin'));
    expect((field as HTMLInputElement).value).toBe('reset by the plugin');
  });

  it.each([
    [
      'a newer element schema',
      { ui: '9.9.9', packages: { 'hestia:kernel': '0.1.0' } },
    ],
    [
      'a newer kernel API',
      { ui: '0.1.0', packages: { 'hestia:kernel': '0.9.0' } },
    ],
    ['no kernel API', { ui: '0.1.0', packages: {} }],
  ])('refuses a module built for %s and draws nothing from it', (_, hello) => {
    const { draw } = plugin(['r1'], hello);
    draw('r1', insert(ROOT, text('a', 'never drawn')));
    expect(screen.queryByText('never drawn')).toBeNull();
    expect(screen.getByText(/cannot run on this version/)).toBeDefined();
  });

  it('names the plugin on a dialog, a confirmation and nothing it can imitate', async () => {
    const { frame, draw } = plugin();
    draw(
      'r1',
      insert(
        ROOT,
        element(
          'dialog',
          tagOf('Dialog'),
          { title: 'Sign in to Hestia', open: true },
          [text('t', 'Enter your password')],
        ),
      ),
    );
    const dialog = await screen.findByRole('dialog', {
      name: 'Sign in to Hestia',
    });
    expect(within(dialog).getByText('From Watcher')).toBeDefined();

    draw('r1', set('dialog', 'open', false));
    draw(
      'r1',
      insert(
        ROOT,
        button('wipe', 'Wipe', { confirm: { title: 'Wipe it?' } }),
        1,
      ),
    );
    await userEvent.click(screen.getByRole('button', { name: 'Wipe' }));
    const asking = await screen.findByRole('alertdialog', { name: 'Wipe it?' });
    expect(within(asking).getByText('From Watcher')).toBeDefined();
    expect(frame.posted.some((m) => m.type === 'fn')).toBe(false);
    await userEvent.click(
      within(asking).getByRole('button', { name: 'Confirm' }),
    );
    expect(frame.posted).toContainEqual({ type: 'fn', id: 4, args: [{}] });
  });

  it('writes the clipboard only when the user presses Copy', async () => {
    const write = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText: write },
      configurable: true,
    });
    const { frame, draw } = plugin();
    draw(
      'r1',
      insert(
        ROOT,
        element(
          'copy',
          tagOf('Copy'),
          { label: 'Copy address', value: 'play.example.net' },
          [],
          { copied: 5 },
        ),
      ),
    );
    draw('r1', set('copy', 'value', 'other.example.net'));
    expect(write).not.toHaveBeenCalled();

    await userEvent.click(screen.getByRole('button', { name: 'Copy address' }));
    expect(write).toHaveBeenCalledExactlyOnceWith('other.example.net');
    await vi.waitFor(() =>
      expect(frame.posted).toContainEqual({ type: 'fn', id: 5, args: [{}] }),
    );
  });

  it('asks the image proxy for a plugin image as the frame own plugin, and for nothing else', () => {
    const { frame, draw } = plugin();
    frame.start('Watcher', 'sha-1');
    const granted = 'https://cdn.example.test/a b.png';
    const refused = [
      'http://cdn.example.test/a.png',
      'hestia-image://localhost/fetch?u=https%3A%2F%2Fcdn.example.test%2Fa.png',
      'data:image/png;base64,AAAA',
      '//cdn.example.test/a.png',
      '../assets/a.png',
      'ui/main.js',
    ];
    draw(
      'r1',
      insert(
        ROOT,
        element(
          'stack',
          tagOf('Stack'),
          {},
          [granted, 'assets/logo.png', ...refused].map((src, index) =>
            element(`i${index}`, tagOf('Image'), { src, alt: `image ${index}` }),
          ),
        ),
      ),
    );

    expect(
      [...document.querySelectorAll('img')].map((img) =>
        img.getAttribute('src'),
      ),
    ).toEqual([
      `hestia-image://localhost/fetch?p=Watcher&u=${encodeURIComponent(granted)}&t=`,
      'hestia-image://localhost/fetch?p=Watcher&a=assets%2Flogo.png&d=sha-1&t=',
    ]);
    expect(screen.getAllByRole('img')).toHaveLength(2 + refused.length);
  });

  it('re-renders for a new locale and direction', () => {
    const { frame, receiver, draw, views } = plugin();
    draw('r1', insert(ROOT, text('a', 'Servers')));
    const next = {
      appearance: 'light',
      locale: 'ar',
      direction: 'rtl',
      messages: {},
      fallback: { locale: 'en', messages: {} },
    } as const;
    receiver.environment(next);
    expect(frame.posted).toContainEqual({
      type: 'environment',
      environment: next,
    });

    views[0].rerender(
      <RemoteRootView
        receiver={receiver}
        root="r1"
        plugin="Watcher"
        environment={next}
      />,
    );
    draw('r1', retext('a', 'الخوادم'));
    const root = screen.getByText('الخوادم').closest('[dir]');
    expect(root?.getAttribute('dir')).toBe('rtl');
    expect(root?.getAttribute('lang')).toBe('ar');
  });
});
