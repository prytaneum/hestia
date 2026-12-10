import { expect, it, vi } from 'vitest';
import { createListeners } from '../../src/module/listeners';

type Listener = (...args: never[]) => unknown;

const element = (
  id: string,
  listener?: Listener,
  children: unknown[] = [],
) => ({
  id,
  type: 1,
  element: 'hestia-table',
  eventListeners: listener && { rowAction: listener },
  children,
});

const insert = (parent: string, node: unknown, index = 0) =>
  [0, parent, node, index] as never;
const remove = (parent: string, index = 0) => [1, parent, index] as never;
const listen = (node: string, listener: Listener | null) =>
  [3, node, 'rowAction', listener, 3] as never;

const idsOf = (records: readonly unknown[]): number[] =>
  JSON.stringify(records)
    .match(/"rowAction":(\d+)/g)
    ?.map((found) => Number(found.slice(12))) ?? [];

it('holds a listener only while its element is in the tree', () => {
  const listeners = createListeners();
  const tree = listeners.tree();
  const spies = Array.from({ length: 50 }, () => vi.fn());
  const ids: number[] = [];

  spies.forEach((spy, i) => {
    const [mapped] = tree.translate([
      insert('~', element(`p${i}`, undefined, [element(`c${i}`, spy)])),
    ]);
    ids.push(...idsOf([mapped]));
    tree.translate([remove('~')]);
  });
  for (const id of ids) listeners.invoke(id, []);
  expect(spies.every((spy) => !spy.mock.calls.length)).toBe(true);

  const first = vi.fn();
  const second = vi.fn();
  const [kept] = tree.translate([insert('~', element('a', first))]);
  const [id] = idsOf([kept]);
  const [replaced] = tree.translate([listen('a', second)]);
  expect(replaced?.[3]).toBe(id);
  listeners.invoke(id as number, []);
  expect([first.mock.calls.length, second.mock.calls.length]).toEqual([0, 1]);

  tree.translate([listen('a', null)]);
  listeners.invoke(id as number, []);
  expect(second).toHaveBeenCalledTimes(1);

  const [again] = tree.translate([listen('a', second)]);
  tree.dispose();
  listeners.invoke(again?.[3] as number, []);
  expect(second).toHaveBeenCalledTimes(1);
});
