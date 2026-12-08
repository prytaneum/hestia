import { expect, it } from 'vitest';
import { load } from '../src/sandbox';

it('runs a module with the worker globals but no way to the build process', () => {
  const read = (body: string) =>
    Object.keys(load(`var HestiaModule = { actions: ${body} };`).actions ?? {});
  expect(read("{ [new URL('https://a.example/x').href]: 1 }")).toEqual([
    'https://a.example/x',
  ]);
  expect(
    read("{ [console.log.constructor('return typeof process')()]: 1 }"),
  ).toEqual(['undefined']);
});

it('gives up on a module that never stops, in microtasks too', () => {
  expect(() =>
    load('var HestiaModule = (async () => { for (;;) await null; })();', 200),
  ).toThrow('the module could not be loaded');
});
