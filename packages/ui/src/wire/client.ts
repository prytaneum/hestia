import type { Fetched, FetchRequest } from '../shared/protocol';
import { decode, encode, type Table } from './codec';

/** The bridge to the daemon, in wire JSON. */
export interface Host {
  fetch(request: FetchRequest): Promise<Fetched>;
  call(interfaceName: string, name: string, args: unknown[]): Promise<unknown>;
  subscribe(
    interfaceName: string,
    deliver: (event: unknown) => void,
  ): () => void;
  request(root: string | null, name: string, args: unknown): Promise<unknown>;
  run(command: string, args: unknown): Promise<void>;
  navigate(path: string): Promise<void>;
}

const used = new Map<string, string>();

/** A generated module records the package version it was built against when it loads. */
export function uses(table: Table, pkg: string) {
  const version = table.versions?.[pkg];
  if (version !== undefined) used.set(pkg, version);
}

/** The packages the loaded API modules were built against, for the hello. */
export const usedPackages = (): Record<string, string> =>
  Object.fromEntries(used);

let bound: Host | undefined;

export function bind(host: Host | undefined) {
  bound = host;
}

export const host = (): Host => {
  if (!bound) throw new Error('no host is bound to the wire client');
  return bound;
};

export async function invoke(
  table: Table,
  interfaceName: string,
  name: string,
  args: unknown[],
): Promise<unknown> {
  const fn = table.functions.find(
    (f) => f.interface === interfaceName && f.name === name,
  );
  if (!fn) throw new Error(`${interfaceName}.${name} is not in the table`);
  if (args.length !== fn.params.length) {
    throw new Error(
      `${interfaceName}.${name} takes ${fn.params.length} arguments`,
    );
  }
  const wire = fn.params.map((param, i) => encode(table, param.type, args[i]));
  const reply = await host().call(interfaceName, name, wire);
  return fn.result === undefined ? undefined : decode(table, fn.result, reply);
}

export function subscribe(
  table: Table,
  interfaceName: string,
  handler: (event: never) => void,
): () => void {
  const topic = table.topics.find((t) => t.interface === interfaceName);
  if (!topic) throw new Error(`${interfaceName} is not a topic`);
  return host().subscribe(interfaceName, (event) =>
    handler(decode(table, topic.event, event) as never),
  );
}
