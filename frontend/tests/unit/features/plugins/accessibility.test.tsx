import { hostHello, tagOf } from '@hestia/ui/host';
import { getAllByRole, getRoles } from '@testing-library/dom';
import { act, render, screen, waitFor } from '@testing-library/react';
import { userEvent } from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import { Receiver, RemoteRootView } from '@/features/plugins/receiver';
import {
  element,
  fakeFrame,
  insert,
  mutate,
  remove,
  ROOT,
  set,
  text,
} from '../../../support/frame';

function plugin() {
  const frame = fakeFrame();
  const receiver = new Receiver(frame, 'Watcher');
  receiver.mount('r1', 'page', 'home', null);
  const view = render(
    <RemoteRootView
      receiver={receiver}
      root="r1"
      plugin="Watcher"
      environment={{ direction: 'ltr', locale: 'en' }}
    />,
  );
  const send = (message: unknown) => act(() => frame.send(message));
  send({ type: 'hello', hello: hostHello() });
  const draw = (...records: unknown[]) => send(mutate('r1', ...records));
  return { frame, view, draw };
}

const tag = (name: Parameters<typeof tagOf>[0]) => tagOf(name);

const NEEDS_NAME = [
  'button',
  'textbox',
  'combobox',
  'switch',
  'checkbox',
  'slider',
  'tab',
  'tablist',
  'table',
  'list',
  'img',
  'dialog',
  'region',
];

describe('accessibility of what a plugin draws', () => {
  it('does not draw an Image without alt', () => {
    const { draw } = plugin();
    draw(insert(ROOT, element('node', tag('Image'), { src: 'a.png' })));
    expect(screen.queryByRole('img')).toBeNull();
  });

  it('keeps focus on a node across an update and moves it to the nearest drawn ancestor when the node goes', async () => {
    const { draw } = plugin();
    draw(
      insert(
        ROOT,
        element('stack', tag('Stack'), {}, [
          element('name', tag('Input'), { label: 'Name', value: 'a' }, [], {
            input: 1,
          }),
          element('go', tag('Button'), { label: 'Go' }, [], { press: 2 }),
        ]),
      ),
    );
    const input = screen.getByRole('textbox', { name: 'Name' });
    input.focus();

    draw(
      set('name', 'label', 'Server name'),
      set('name', 'placeholder', 'smp'),
      insert('stack', text('note', 'saved'), 2),
    );
    expect(screen.getByRole('textbox', { name: 'Server name' })).toBe(input);
    expect(document.activeElement).toBe(input);

    draw(set('name', 'label', undefined));
    await waitFor(() =>
      expect((document.activeElement as HTMLElement)?.dataset.remote).toBe(
        'r1/stack',
      ),
    );

    screen.getByRole('button', { name: 'Go' }).focus();
    draw(remove('stack', 1));
    await waitFor(() =>
      expect((document.activeElement as HTMLElement)?.dataset.remote).toBe(
        'r1/stack',
      ),
    );
  });

  it('traps focus in a dialog, closes it on Escape even if the plugin does not answer, returns focus and reopens', async () => {
    const { frame, draw } = plugin();
    draw(
      insert(
        ROOT,
        element('open', tag('Button'), { label: 'Open' }, [], { press: 1 }),
        0,
      ),
      insert(
        ROOT,
        element(
          'dialog',
          tag('Dialog'),
          { title: 'Rename', open: false },
          [
            element('field', tag('Input'), { label: 'Name', value: '' }),
            element('save', tag('Button'), { label: 'Save' }),
          ],
          { close: 3 },
        ),
        1,
      ),
    );
    const opener = screen.getByRole('button', { name: 'Open' });
    opener.focus();
    draw(set('dialog', 'open', true));

    const dialog = await screen.findByRole('dialog', { name: 'Rename' });
    await waitFor(() =>
      expect(dialog.contains(document.activeElement)).toBe(true),
    );
    for (let step = 0; step < 6; step++) {
      await userEvent.tab();
      await waitFor(() =>
        expect(dialog.contains(document.activeElement)).toBe(true),
      );
    }

    await userEvent.keyboard('{Escape}');
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(frame.posted).toContainEqual({ type: 'fn', id: 3, args: [{}] });
    expect(document.activeElement).toBe(opener);

    draw(set('dialog', 'open', false));
    draw(set('dialog', 'open', true));
    expect(await screen.findByRole('dialog', { name: 'Rename' })).toBeDefined();
  });

  it('exposes every element with its role and name, and nothing nameless', async () => {
    const { draw, view } = plugin();
    const label = (props: object) => ({ label: 'Name', ...props });
    draw(
      insert(
        ROOT,
        element('page', tag('Page'), { title: 'Everything' }, [
          element('stack', tag('Stack'), { direction: 'horizontal' }, [
            element('text', tag('Text'), { variant: 'heading' }, [
              text('t1', 'Heading'),
            ]),
            element('body', tag('Text'), {}, [text('t2', 'Body')]),
            element('badge', tag('Badge'), { tone: 'success' }, [
              text('t3', 'New'),
            ]),
          ]),
          element('grid', tag('Grid'), { columns: 2 }, [text('t4', 'Cell')]),
          element('section', tag('Section'), { title: 'Section' }, [
            text('t5', 'Inside'),
          ]),
          element(
            'tabs',
            tag('Tabs'),
            {
              label: 'Views',
              tabs: [
                { id: 'a', label: 'A' },
                { id: 'b', label: 'B' },
              ],
              value: 'a',
            },
            [text('t6', 'Panel A')],
          ),
          element('table', tag('Table'), {
            label: 'Servers',
            rowKey: 'id',
            rows: [{ id: 'smp', name: 'SMP' }],
            columns: [{ key: 'name', label: 'Name' }],
            rowActions: [{ id: 'start', label: 'Start' }],
          }),
          element(
            'list',
            tag('List'),
            {
              label: 'Items',
              items: [{ id: 'a', title: 'One', description: 'First' }],
            },
            [],
            { select: 1 },
          ),
          element('image', tag('Image'), { src: 'a.png', alt: 'A server' }),
          element('decor', tag('Image'), { src: 'a.png', alt: '' }),
          element('empty', tag('Empty'), {
            title: 'Nothing',
            description: 'Add one',
          }),
          element('input', tag('Input'), label({ value: 'x' })),
          element(
            'select',
            tag('Select'),
            label({
              value: 'a',
              options: [
                { value: 'a', label: 'Alpha' },
                { value: 'b', label: 'Beta' },
              ],
            }),
          ),
          element('switch', tag('Switch'), label({ checked: true })),
          element('checkbox', tag('Checkbox'), label({ checked: false })),
          element(
            'slider',
            tag('Slider'),
            label({ value: 2, min: 0, max: 10 }),
          ),
          element('button', tag('Button'), { label: 'Go' }),
          element('copy', tag('Copy'), { label: 'Copy', value: 'x' }),
          element('frame', tag('Frame'), {
            title: 'Docs',
            src: 'assets/docs.html',
          }),
        ]),
      ),
    );

    const named: [string, string, object?][] = [
      ['region', 'Everything'],
      ['heading', 'Everything'],
      ['tablist', 'Views'],
      ['tab', 'A', { selected: true }],
      ['tabpanel', 'A'],
      ['table', 'Servers'],
      ['columnheader', 'Name'],
      ['button', 'Start: smp'],
      ['list', 'Items'],
      ['img', 'A server'],
      ['textbox', 'Name'],
      ['combobox', 'Name'],
      ['switch', 'Name'],
      ['checkbox', 'Name'],
      ['button', 'Go'],
      ['button', 'Copy'],
      ['region', 'Docs'],
    ];
    for (const [role, name, state] of named) {
      expect(
        screen.getAllByRole(role, { name, ...state }),
        `${role} ${name}`,
      ).not.toHaveLength(0);
    }
    // jsdom has no layout, so Base UI keeps the thumb `visibility: hidden` and it has no computed name.
    const slider = screen.getByRole('slider', { hidden: true });
    expect(
      document.getElementById(slider.getAttribute('aria-labelledby') ?? '')
        ?.textContent,
    ).toBe('Name');
    expect(screen.getAllByRole('listitem')).toHaveLength(1);
    expect(screen.getAllByRole('img')).toHaveLength(1);
    expect(screen.getByRole('status').textContent).toContain('Nothing');

    for (const [role, elements] of Object.entries(getRoles(view.container))) {
      if (!NEEDS_NAME.includes(role)) continue;
      const withName = getAllByRole(view.container, role, { name: /\S/ });
      for (const el of elements) expect(withName, role).toContain(el);
    }

    draw(
      insert(
        ROOT,
        element('dialog', tag('Dialog'), { title: 'Rename', open: true }, [
          text('d', 'Pick a name'),
        ]),
        1,
      ),
    );
    expect(await screen.findByRole('dialog', { name: 'Rename' })).toBeDefined();
  });
});
