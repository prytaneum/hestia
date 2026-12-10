import { createElement } from 'react';
import { expect, it } from 'vitest';
import { Button, Image, Table } from '../../src';
import { checkElement } from '../../src/host';
import { accept as acceptHello } from '../../src/shared/hello';

it('refuses a tree that lacks an accessible name, in the types and in the schema', () => {
  // @ts-expect-error
  createElement(Image, { src: 'assets/a.png' });
  // @ts-expect-error
  createElement(Button, {});
  // @ts-expect-error
  createElement(Table, { rows: [], rowKey: 'id', columns: [] });
  createElement(Image, { src: 'assets/a.png', alt: '' });
  createElement(Button, { label: 'Go' });
  createElement(Table, {
    label: 'Servers',
    rows: [],
    rowKey: 'id',
    columns: [],
  });

  const ownProto = structuredClone(
    Object.defineProperty({ src: 'a', alt: '' }, '__proto__', {
      value: { polluted: true },
      enumerable: true,
      configurable: true,
      writable: true,
    }),
  );
  const refused: [string, Record<string, unknown>, string][] = [
    ...['constructor', 'toString', 'valueOf', 'hasOwnProperty'].map(
      (key): [string, Record<string, unknown>, string] => [
        'hestia-image',
        { src: 'a', alt: '', [key]: 'x' },
        key,
      ],
    ),
    ['hestia-image', ownProto, '__proto__'],
    ['hestia-image', { src: 'assets/a.png' }, 'alt'],
    ['hestia-button', { label: ' ' }, 'label'],
    ['hestia-table', { rows: [], rowKey: 'id', columns: [] }, 'label'],
    ['hestia-input', { label: 'Name', value: '', type: 'password' }, 'type'],
    ['hestia-switch', { label: 'On', checked: 'yes' }, 'checked'],
    [
      'hestia-list',
      { label: 'Items', items: [{ id: 'a', title: '' }] },
      'items.0.title',
    ],
    ['hestia-image', { src: 'a', alt: '', onclick: 'x' }, 'onclick'],
  ];
  for (const [tag, properties, path] of refused) {
    expect(checkElement(tag, properties)?.path, tag).toBe(path);
  }
  expect(checkElement('hestia-image', { src: 'a', alt: '' })).toBeUndefined();
  for (const tag of ['script', 'constructor', 'toString']) {
    expect(checkElement(tag, {})?.reason).toBe('not an allowed element');
  }
});

it('accepts a bundle only from the same 0.y line at or below the host patch', () => {
  const host = {
    ui: '0.2.3',
    packages: { 'hestia:kernel': '0.1.4', 'hestia:servers': '0.1.0' },
  };
  const built = (ui: string, packages: Record<string, string>) =>
    acceptHello({ ui, packages }, host).ok;

  expect(built('0.2.3', { 'hestia:kernel': '0.1.4' })).toBe(true);
  expect(
    built('0.2.0', { 'hestia:kernel': '0.1.0', 'hestia:servers': '0.1.0' }),
  ).toBe(true);
  expect(built('0.2.4', { 'hestia:kernel': '0.1.0' })).toBe(false);
  expect(built('0.3.0', { 'hestia:kernel': '0.1.0' })).toBe(false);
  expect(built('0.2.0', { 'hestia:kernel': '0.1.5' })).toBe(false);
  expect(built('0.2.0', { 'hestia:kernel': '0.2.0' })).toBe(false);
  expect(built('0.2.0', { 'hestia:content': '0.1.0' })).toBe(false);
  expect(built('0.2.0', {})).toBe(false);
  expect(built('0.2.0', { 'hestia:kernel': 'latest' })).toBe(false);
  expect(
    acceptHello({ ui: '0.0.1', packages: {} }, { ui: '0.0.2', packages: {} })
      .ok,
  ).toBe(false);
});
