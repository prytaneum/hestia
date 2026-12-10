import { expect, it } from 'vitest';
import { load } from '../../src/tools/sandbox';

const read = (body: string) =>
  Object.keys(load(`var HestiaModule = { actions: ${body} };`).actions ?? {});

it('runs a module with the worker globals', () => {
  expect(read("{ [new URL('https://a.example/x').href]: 1 }")).toEqual([
    'https://a.example/x',
  ]);
});

it.each([
  "this.constructor.constructor('return typeof process')()",
  "globalThis.constructor.constructor('return typeof process')()",
  "Object.getPrototypeOf(globalThis).constructor.constructor('return typeof process')()",
  "(() => {}).constructor('return typeof process')()",
])('gives a module no way to the build process: %s', (probe) => {
  expect(read(`{ [${probe}]: 1 }`)).toEqual(['undefined']);
});

it('gives up on a module that never stops, in microtasks too', () => {
  expect(() =>
    load('var HestiaModule = (async () => { for (;;) await null; })();', 200),
  ).toThrow('the module could not be loaded');
});
