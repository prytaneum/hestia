import {
  MUTATION_TYPE_INSERT_CHILD,
  MUTATION_TYPE_UPDATE_PROPERTY,
  NODE_TYPE_ELEMENT,
  type RemoteMutationRecord,
  type RemoteNodeSerialization,
  UPDATE_PROPERTY_TYPE_EVENT_LISTENER,
} from '@remote-dom/core';

export type Catalogue = Readonly<Record<string, string>>;

export interface Entry {
  kind: 'server' | 'instance';
  id: string;
}

export interface Environment {
  appearance: 'light' | 'dark';
  locale: string;
  direction: 'ltr' | 'rtl';
  messages: Catalogue;
  fallback: { locale: string; messages: Catalogue };
}

export interface Hello {
  ui: string;
  packages: Readonly<Record<string, string>>;
}

type HeaderPairs = [name: string, value: string][];

/** A `fetch` in wire form; `body` is padded base64. */
export interface FetchRequest {
  method: string;
  url: string;
  headers: HeaderPairs;
  body: string;
}

export interface Fetched {
  status: number;
  headers: HeaderPairs;
  body: string;
}

export interface PluginErrorWire {
  tag: string;
  val?: string;
}

export type Contribution = 'page' | 'widget';

export type ConsoleLevel = 'debug' | 'info' | 'warn' | 'error';

export type ToWorker =
  | { type: 'environment'; environment: Environment }
  | {
      type: 'render';
      root: string;
      kind: Contribution;
      id: string;
      entry: Entry | null;
    }
  | { type: 'unmount'; root: string }
  | { type: 'action'; call: number; id: string; entry: Entry | null }
  | { type: 'fn'; id: number; args: unknown[] }
  | { type: 'reply'; call: number; ok: true; value: unknown }
  | { type: 'reply'; call: number; ok: false; error: PluginErrorWire }
  | { type: 'event'; sub: number; event: unknown }
  | { type: 'ping' };

/** In `mutate`, an event listener is a number (its id for `fn`) where a function would be. */
export type FromWorker =
  | { type: 'hello'; hello: Hello }
  | { type: 'mutate'; root: string; records: RemoteMutationRecord[] }
  | {
      type: 'call';
      call: number;
      interface: string;
      function: string;
      args: unknown[];
    }
  | { type: 'subscribe'; sub: number; interface: string }
  | { type: 'unsubscribe'; sub: number }
  | {
      type: 'request';
      call: number;
      /** The root whose view the request is about, which the host maps to that view's entry. */
      root: string | null;
      name: string;
      args: unknown;
    }
  | { type: 'run'; call: number; command: string; args: unknown }
  | { type: 'navigate'; call: number; path: string }
  | { type: 'fetch'; call: number; request: FetchRequest }
  | { type: 'done'; call: number; error?: string }
  | { type: 'console'; level: ConsoleLevel; text: string }
  | { type: 'failed'; root: string; reason: string }
  | { type: 'pong' };

export type ToFrame =
  | { type: 'start'; environment: Environment }
  | { type: 'terminate' };

export type FromFrame = { type: 'crashed'; message: string };

type Convert = (listener: unknown, node: string, event: string) => unknown;

function mapNode(
  node: RemoteNodeSerialization,
  convert: Convert,
): RemoteNodeSerialization {
  if (node.type !== NODE_TYPE_ELEMENT) return node;
  const { eventListeners, children } = node;
  return {
    ...node,
    eventListeners:
      eventListeners &&
      (Object.fromEntries(
        Object.entries(eventListeners).map(([event, fn]) => [
          event,
          convert(fn, node.id, event),
        ]),
      ) as typeof eventListeners),
    children: children.map((child) => mapNode(child, convert)),
  };
}

export function mapRecord(
  record: RemoteMutationRecord,
  convert: Convert,
): RemoteMutationRecord {
  if (record[0] === MUTATION_TYPE_INSERT_CHILD) {
    return [record[0], record[1], mapNode(record[2], convert), record[3]];
  }
  if (
    record[0] === MUTATION_TYPE_UPDATE_PROPERTY &&
    record[4] === UPDATE_PROPERTY_TYPE_EVENT_LISTENER
  ) {
    const [type, id, event, listener, kind] = record;
    return [
      type,
      id,
      event,
      listener == null ? listener : convert(listener, id, event),
      kind,
    ];
  }
  return record;
}

export const mapListeners = (
  records: readonly RemoteMutationRecord[],
  convert: Convert,
) => records.map((record) => mapRecord(record, convert));
