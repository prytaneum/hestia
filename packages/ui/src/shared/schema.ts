export interface Issue {
  path: string;
  reason: string;
}

export interface Schema<T, Optional extends boolean = false> {
  readonly optional: Optional;
  readonly check: (value: unknown) => Issue | undefined;
  readonly type?: T;
}

type Any = Schema<unknown, boolean>;
export type Shape = Record<string, Any>;

export type TypeOf<S> = S extends Schema<infer T, boolean> ? T : never;

export type Infer<S extends Shape> = {
  [K in keyof S as S[K]['optional'] extends true ? never : K]: TypeOf<S[K]>;
} & {
  [K in keyof S as S[K]['optional'] extends true ? K : never]?: TypeOf<S[K]>;
};

const issue = (reason: string, path = ''): Issue => ({ path, reason });

const make = <T>(check: (value: unknown) => Issue | undefined): Schema<T> => ({
  optional: false,
  check,
});

const prefixed = (segment: string, found: Issue | undefined) =>
  found &&
  issue(found.reason, found.path ? `${segment}.${found.path}` : segment);

export const text = () =>
  make<string>((v) =>
    typeof v === 'string' ? undefined : issue('expected a string'),
  );

export const name = () =>
  make<string>((v) =>
    typeof v === 'string' && v.trim() !== ''
      ? undefined
      : issue('an accessible name is required'),
  );

export const count = (low: number, high: number) =>
  make<number>((v) =>
    typeof v === 'number' && Number.isFinite(v) && v >= low && v <= high
      ? undefined
      : issue(`expected a number from ${low} to ${high}`),
  );

export const flag = () =>
  make<boolean>((v) =>
    typeof v === 'boolean' ? undefined : issue('expected a boolean'),
  );

export const choice = <const T extends readonly string[]>(...options: T) =>
  make<T[number]>((v) =>
    typeof v === 'string' && options.includes(v)
      ? undefined
      : issue(`expected one of ${options.join(', ')}`),
  );

const isRecord = (v: unknown): v is Record<string, unknown> =>
  typeof v === 'object' && v !== null && !Array.isArray(v);

export const rows = () =>
  make<readonly object[]>((v) => {
    if (!Array.isArray(v)) return issue('expected a list');
    const bad = v.findIndex((row) => !isRecord(row));
    return bad < 0 ? undefined : issue('expected an object', String(bad));
  });

export const list = <T>(item: Schema<T, boolean>) =>
  make<readonly T[]>((v) => {
    if (!Array.isArray(v)) return issue('expected a list');
    for (const [i, entry] of v.entries()) {
      const found = prefixed(String(i), item.check(entry));
      if (found) return found;
    }
  });

export const shape = <S extends Shape>(fields: S) =>
  make<Infer<S>>((v) => {
    if (!isRecord(v)) return issue('expected an object');
    for (const key of Object.keys(v)) {
      if (!Object.hasOwn(fields, key)) return issue('an unknown property', key);
    }
    for (const [key, schema] of Object.entries(fields)) {
      if (v[key] === undefined && !schema.optional) {
        return issue(
          schema.check(undefined)?.reason ?? 'a property is missing',
          key,
        );
      }
      const found =
        v[key] === undefined ? undefined : prefixed(key, schema.check(v[key]));
      if (found) return found;
    }
  });

export const optional = <T>(schema: Schema<T, boolean>) =>
  ({ ...schema, optional: true }) as Schema<T | undefined, true>;
