import { describe, expect, it, vi } from 'vitest';
import { bind, type Host } from '#/wire/client';
import { decode, encode, WireError } from '#/wire/codec';
import { table, vectors } from './fixture';
import { build, echo, size } from './generated/shapes/calls';
import { onSampleChanged } from './generated/shapes/on-sample-changed';
import type { Sample } from './generated/shapes/types';

const sample = { named: 'test:shapes/types.sample' } as const;

describe('every type family crosses the wire and back', () => {
  it.each(vectors.valid.map((value, i) => [i, value] as const))(
    'vector %i decodes to the module’s types and encodes to the same JSON',
    (_, wire) => {
      const value = decode(table, sample, wire);
      expect(encode(table, sample, value)).toEqual(wire);
    },
  );

  it('gives a module bigint, bytes, null and tagged variants', () => {
    const value = decode(table, sample, vectors.valid[0]) as Sample;
    expect(value.wide).toBe(18446744073709551615n);
    expect(value.signed).toBe(-9223372036854775808n);
    expect(value.maybeWide).toBe(9007199254740993n);
    expect(value.payload).toEqual(new Uint8Array([0, 1, 2, 255]));
    expect(value.shape).toEqual({ tag: 'circle', val: { x: -1, y: 2 } });
    expect(value.outcome).toEqual({ tag: 'ok', val: 42n });
    expect(value.done).toEqual({ tag: 'ok' });
    const other = decode(table, sample, vectors.valid[1]) as Sample;
    expect(other.maybe).toBeNull();
    expect(other.noError).toEqual({ tag: 'err' });
  });
});

describe('a value that does not fit its type is refused', () => {
  it.each(vectors.invalid.map((c) => [c.why, c] as const))('%s', (_, c) => {
    const wire = structuredClone(vectors.valid[0]);
    const [, ...rest] = c.pointer.split('/');
    const key = rest.pop() as string;
    let parent: Record<string, unknown> = wire;
    for (const step of rest) parent = parent[step] as Record<string, unknown>;
    if (c.remove) delete parent[key];
    else parent[key] = c.value;
    const error = (() => {
      try {
        decode(table, sample, wire);
      } catch (e) {
        return e;
      }
    })();
    expect(error).toBeInstanceOf(WireError);
    const path = (error as WireError).path.join('.');
    const expected = c.at ?? c.pointer.slice(1);
    expect(path === expected || path.startsWith(`${expected}.`)).toBe(true);
  });

  it.each([
    ['a number for a u64', 'u64', 5],
    ['a bigint past u64', 'u64', 2n ** 64n],
    ['a bigint past s64', 's64', 2n ** 63n],
    ['a fraction for an integer', 'u32', 1.5],
    ['an array for bytes', { list: 'u8' }, [1, 2]],
    ['undefined for none', { option: 'string' }, undefined],
    ['NaN', 'f64', Number.NaN],
  ] as const)('when encoding: %s', (_, type, value) => {
    expect(() => encode(table, type, value)).toThrow(WireError);
  });

  it('names the path and never the value', () => {
    const wire = { ...vectors.valid[0], wide: 'hunter2-not-a-number' };
    expect(() => decode(table, sample, wire)).toThrow(/^wide: /);
    expect(() => decode(table, sample, wire)).not.toThrow(/hunter2/);
  });
});

describe('the generated client', () => {
  const host = (call: Host['call'], subscribe?: Host['subscribe']) =>
    bind({ call, subscribe: subscribe ?? vi.fn(() => () => {}) });

  it('sends wire JSON and answers module types', async () => {
    const wire = vectors.valid[0];
    const call = vi.fn(async () => wire);
    host(call);
    const value = decode(table, sample, wire) as Sample;
    const answer = await echo(value, null);
    expect(call).toHaveBeenCalledWith('test:shapes/calls', 'echo', [
      wire,
      null,
    ]);
    expect(answer).toEqual(value);
  });

  it('carries bytes in and a 64-bit answer out', async () => {
    const call = vi.fn(async () => '9007199254740993');
    host(call);
    expect(await size(new Uint8Array([0, 1, 2, 255]))).toBe(9007199254740993n);
    expect(call).toHaveBeenCalledWith('test:shapes/calls', 'size', [
      'AAEC/w==',
    ]);
  });

  it('answers nothing for a function with no value', async () => {
    host(vi.fn(async () => null));
    expect(await build('x')).toBeUndefined();
  });

  it('refuses an argument that does not fit before calling', async () => {
    const call = vi.fn();
    host(call);
    await expect(size([1, 2] as unknown as Uint8Array)).rejects.toThrow(
      WireError,
    );
    expect(call).not.toHaveBeenCalled();
  });

  it('delivers a topic event decoded, and unsubscribes', () => {
    const stop = vi.fn();
    let deliver: (event: unknown) => void = () => {};
    host(vi.fn(), (name, fn) => {
      expect(name).toBe('test:shapes/on-sample-changed');
      deliver = fn;
      return stop;
    });
    const handler = vi.fn();
    const unsubscribe = onSampleChanged(handler);
    deliver({ id: '9007199254740993' });
    expect(handler).toHaveBeenCalledWith({ id: 9007199254740993n });
    unsubscribe();
    expect(stop).toHaveBeenCalled();
  });
});
