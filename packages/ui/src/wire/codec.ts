export type WireType =
  | 'bool'
  | 'u8'
  | 'u16'
  | 'u32'
  | 'u64'
  | 's8'
  | 's16'
  | 's32'
  | 's64'
  | 'f32'
  | 'f64'
  | 'char'
  | 'string'
  | { list: WireType }
  | { option: WireType }
  | { tuple: WireType[] }
  | { result: { ok?: WireType; err?: WireType } }
  | { named: string };

export interface Field {
  name: string;
  type: WireType;
}

export interface Case {
  name: string;
  type?: WireType;
}

export type Def =
  | { record: Field[] }
  | { variant: Case[] }
  | { enum: string[] };

export interface WireFunction {
  interface: string;
  name: string;
  params: Field[];
  result?: WireType;
  long: boolean;
  /** Seconds a call may take. */
  timeout: number;
}

export interface Topic {
  interface: string;
  event: WireType;
}

export interface Table {
  types: Record<string, Def>;
  functions: WireFunction[];
  topics: Topic[];
  /** The version of each package the table lists. */
  versions?: Record<string, string>;
}

export class WireError extends Error {
  constructor(
    readonly path: string[],
    readonly reason: string,
  ) {
    super(`${path.join('.')}: ${reason}`);
  }

  prefix(segment: string) {
    this.path.unshift(segment);
    this.message = `${this.path.join('.')}: ${this.reason}`;
  }
}

type Direction = 'encode' | 'decode';

export const camel = (name: string) =>
  name.replace(/-([a-z0-9])/g, (_, c: string) => c.toUpperCase());

const fail = (reason: string): never => {
  throw new WireError([], reason);
};

const at = <T>(segment: string, run: () => T): T => {
  try {
    return run();
  } catch (error) {
    if (error instanceof WireError) error.prefix(segment);
    throw error;
  }
};

const INTEGERS = {
  u8: [0, 0xff],
  u16: [0, 0xffff],
  u32: [0, 0xffffffff],
  s8: [-0x80, 0x7f],
  s16: [-0x8000, 0x7fff],
  s32: [-0x80000000, 0x7fffffff],
} as const;

const WIDE = {
  u64: { low: 0n, high: 2n ** 64n - 1n, canonical: /^(0|[1-9][0-9]*)$/ },
  s64: {
    low: -(2n ** 63n),
    high: 2n ** 63n - 1n,
    canonical: /^(0|-?[1-9][0-9]*)$/,
  },
} as const;

const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

const isList = (value: unknown, length?: number): value is unknown[] =>
  Array.isArray(value) && (length === undefined || value.length === length);

/**
 * Converts a WIT value between a module and wire JSON. `u64` and `s64` are a `bigint` in a module
 * and a canonical decimal string on the wire; `list<u8>` is a `Uint8Array` and padded base64.
 * An error names the path, never the value.
 */
export const encode = (table: Table, type: WireType, value: unknown): unknown =>
  walk(table, type, value, 'encode');

export const decode = (table: Table, type: WireType, wire: unknown): unknown =>
  walk(table, type, wire, 'decode');

function walk(
  table: Table,
  type: WireType,
  value: unknown,
  dir: Direction,
): unknown {
  if (typeof type === 'string') return primitive(type, value, dir);
  if ('list' in type) {
    if (type.list === 'u8') return bytes(value, dir);
    const items = isList(value) ? value : fail('expected a list');
    return items.map((item, i) =>
      at(String(i), () => walk(table, type.list, item, dir)),
    );
  }
  if ('option' in type) {
    return value === null ? null : walk(table, type.option, value, dir);
  }
  if ('tuple' in type) {
    const items = isList(value, type.tuple.length)
      ? value
      : fail('expected a tuple of the declared length');
    return type.tuple.map((item, i) =>
      at(String(i), () => walk(table, item, items[i], dir)),
    );
  }
  if ('result' in type) {
    const { ok, err } = type.result;
    return tagged(value, { ok, err }, (payload, inner) =>
      walk(table, payload, inner, dir),
    );
  }
  const def =
    table.types[type.named] ?? fail('a type the table does not define');
  if ('record' in def) return record(table, def.record, value, dir);
  if ('variant' in def) {
    const cases = Object.fromEntries(def.variant.map((c) => [c.name, c.type]));
    return tagged(value, cases, (payload, inner) =>
      walk(table, payload, inner, dir),
    );
  }
  if (typeof value === 'string' && def.enum.includes(value)) return value;
  return fail('an unknown enum case');
}

function primitive(type: string, value: unknown, dir: Direction): unknown {
  switch (type) {
    case 'bool':
      return typeof value === 'boolean' ? value : fail('expected a boolean');
    case 'f32':
    case 'f64':
      return typeof value === 'number' && Number.isFinite(value)
        ? value
        : fail('expected a finite number');
    case 'char':
      return typeof value === 'string' && [...value].length === 1
        ? value
        : fail('expected one character');
    case 'string':
      return typeof value === 'string' ? value : fail('expected a string');
    case 'u64':
    case 's64':
      return wide(type, value, dir);
    default: {
      const [low, high] = INTEGERS[type as keyof typeof INTEGERS];
      return typeof value === 'number' &&
        Number.isInteger(value) &&
        value >= low &&
        value <= high
        ? value
        : fail('expected an integer in range');
    }
  }
}

function wide(type: 'u64' | 's64', value: unknown, dir: Direction): unknown {
  const { low, high, canonical } = WIDE[type];
  const number =
    dir === 'encode'
      ? typeof value === 'bigint'
        ? value
        : fail('expected a bigint')
      : typeof value === 'string' && canonical.test(value)
        ? BigInt(value)
        : fail('expected a canonical decimal string');
  if (number < low || number > high) fail('expected a 64-bit integer in range');
  return dir === 'encode' ? number.toString() : number;
}

function bytes(value: unknown, dir: Direction): unknown {
  if (dir === 'encode') {
    return value instanceof Uint8Array
      ? toBase64(value)
      : fail('expected a Uint8Array');
  }
  if (typeof value !== 'string') return fail('expected base64');
  return fromBase64(value) ?? fail('expected padded standard base64');
}

export function fromBase64(text: string): Uint8Array<ArrayBuffer> | undefined {
  try {
    const raw = Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
    if (toBase64(raw) === text) return raw;
  } catch {}
}

export function toBase64(raw: Uint8Array): string {
  let binary = '';
  for (let i = 0; i < raw.length; i += 0x8000) {
    binary += String.fromCharCode(...raw.subarray(i, i + 0x8000));
  }
  return btoa(binary);
}

function record(
  table: Table,
  fields: Field[],
  value: unknown,
  dir: Direction,
): unknown {
  const object = isObject(value) ? value : fail('expected an object');
  const names = fields.map((f) => camel(f.name));
  if (Object.keys(object).length !== names.length) {
    fail('expected exactly the record’s fields');
  }
  return Object.fromEntries(
    fields.map((field, i) => {
      const key = names[i];
      if (!(key in object)) return at(key, () => fail('a field is missing'));
      return [key, at(key, () => walk(table, field.type, object[key], dir))];
    }),
  );
}

function tagged(
  value: unknown,
  cases: Record<string, WireType | undefined>,
  inner: (type: WireType, value: unknown) => unknown,
): unknown {
  const object = isObject(value) ? value : fail('expected { tag, val? }');
  if (Object.keys(object).some((k) => k !== 'tag' && k !== 'val')) {
    fail('expected { tag, val? }');
  }
  const tag = object.tag;
  if (typeof tag !== 'string' || !Object.hasOwn(cases, tag)) {
    return fail('expected the tag of a declared case');
  }
  const type = cases[tag];
  if (type === undefined) {
    if ('val' in object) fail('a case with no payload carries no val');
    return { tag };
  }
  if (!('val' in object)) fail('a case with a payload needs val');
  return { tag, val: at('val', () => inner(type, object.val)) };
}
