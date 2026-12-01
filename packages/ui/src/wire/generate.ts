import { camel, type Table, type WireType } from './codec';

export interface Imports {
  client: string;
  codec: string;
}

const PRIMITIVES: Record<string, string> = {
  bool: 'boolean',
  u8: 'number',
  u16: 'number',
  u32: 'number',
  s8: 'number',
  s16: 'number',
  s32: 'number',
  u64: 'bigint',
  s64: 'bigint',
  f32: 'number',
  f64: 'number',
  char: 'string',
  string: 'string',
};

const pascal = (name: string) => {
  const word = camel(name);
  return word[0].toUpperCase() + word.slice(1);
};

const packageOf = (iface: string) =>
  iface.slice(iface.indexOf(':') + 1, iface.indexOf('/'));
const interfaceOf = (iface: string) => iface.slice(iface.indexOf('/') + 1);
const path = (iface: string) => `${packageOf(iface)}/${interfaceOf(iface)}`;
const ownerOf = (key: string) => key.slice(0, key.lastIndexOf('.'));
const typeNameOf = (key: string) => pascal(key.slice(key.lastIndexOf('.') + 1));

function tsType(type: WireType, uses: Set<string>): string {
  if (typeof type === 'string') return PRIMITIVES[type];
  if ('list' in type) {
    return type.list === 'u8'
      ? 'Uint8Array'
      : `Array<${tsType(type.list, uses)}>`;
  }
  if ('option' in type) return `${tsType(type.option, uses)} | null`;
  if ('tuple' in type) {
    return `[${type.tuple.map((item) => tsType(item, uses)).join(', ')}]`;
  }
  if ('result' in type) {
    return (['ok', 'err'] as const)
      .map((tag) => {
        const payload = type.result[tag];
        return payload === undefined
          ? `{ tag: '${tag}' }`
          : `{ tag: '${tag}'; val: ${tsType(payload, uses)} }`;
      })
      .join(' | ');
  }
  uses.add(type.named);
  return typeNameOf(type.named);
}

function definitions(table: Table, owner: string, uses: Set<string>): string[] {
  return Object.entries(table.types)
    .filter(([key]) => ownerOf(key) === owner)
    .map(([key, def]) => {
      const name = typeNameOf(key);
      if ('enum' in def) {
        return `export type ${name} = ${def.enum.map((c) => `'${c}'`).join(' | ')};`;
      }
      if ('record' in def) {
        const fields = def.record.map(
          (f) => `  ${camel(f.name)}: ${tsType(f.type, uses)};`,
        );
        return `export interface ${name} {\n${fields.join('\n')}\n}`;
      }
      const cases = def.variant.map((c) =>
        c.type === undefined
          ? `  | { tag: '${c.name}' }`
          : `  | { tag: '${c.name}'; val: ${tsType(c.type, uses)} }`,
      );
      return `export type ${name} =\n${cases.join('\n')};`;
    });
}

const relative = (from: string, to: string) =>
  packageOf(from) === packageOf(to) ? `./${interfaceOf(to)}` : `../${path(to)}`;

export function generate(
  table: Table,
  imports: Imports,
): Record<string, string> {
  const tableSource = `import type { Table } from '${imports.codec}';\n\nexport const table: Table = ${JSON.stringify(table, null, 2)};\n`;
  const interfaces = new Set([
    ...Object.keys(table.types).map(ownerOf),
    ...table.functions.map((f) => f.interface),
    ...table.topics.map((t) => t.interface),
  ]);
  const files: Record<string, string> = { 'table.ts': tableSource };
  for (const iface of [...interfaces].sort()) {
    const uses = new Set<string>();
    const body = definitions(table, iface, uses);
    const runtime = new Set<string>();
    for (const fn of table.functions.filter((f) => f.interface === iface)) {
      runtime.add('invoke');
      const params = fn.params.map(
        (p) => `${camel(p.name)}: ${tsType(p.type, uses)}`,
      );
      const result = fn.result === undefined ? 'void' : tsType(fn.result, uses);
      const args = fn.params.map((p) => camel(p.name)).join(', ');
      body.push(
        `export function ${camel(fn.name)}(${params.join(', ')}): Promise<${result}> {\n  return invoke(table, '${iface}', '${fn.name}', [${args}]) as Promise<${result}>;\n}`,
      );
    }
    for (const topic of table.topics.filter((t) => t.interface === iface)) {
      runtime.add('subscribe');
      body.push(
        `export function ${camel(interfaceOf(iface))}(handler: (event: ${tsType(topic.event, uses)}) => void): () => void {\n  return subscribe(table, '${iface}', handler);\n}`,
      );
    }
    const head = [
      '// Generated from the WIT by scripts/gen-wire.sh. Do not edit.',
    ];
    if (runtime.size > 0) {
      runtime.add('uses');
      head.push(
        `import { ${[...runtime].sort().join(', ')} } from '${imports.client}';`,
        `import { table } from '../table';`,
      );
    }
    const foreign = new Map<string, string[]>();
    for (const key of uses) {
      if (ownerOf(key) === iface) continue;
      foreign.set(ownerOf(key), [
        ...(foreign.get(ownerOf(key)) ?? []),
        typeNameOf(key),
      ]);
    }
    for (const [owner, names] of [...foreign].sort()) {
      const list = [...new Set(names)].sort().join(', ');
      head.push(
        `import type { ${list} } from '${relative(iface, owner)}';`,
        `export type { ${list} } from '${relative(iface, owner)}';`,
      );
    }
    if (runtime.size > 0) {
      body.unshift(`uses(table, '${iface.slice(0, iface.indexOf('/'))}');`);
    }
    files[`${path(iface)}.ts`] = `${head.join('\n')}\n\n${body.join('\n\n')}\n`;
  }
  return files;
}
