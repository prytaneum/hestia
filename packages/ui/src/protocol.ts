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

export interface PluginErrorWire {
  tag: string;
  val?: string;
}

export type Contribution = 'page' | 'widget';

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
  | { type: 'done'; call: number; error?: string }
  | { type: 'failed'; root: string; reason: string }
  | { type: 'pong' };

export type ToFrame =
  | { type: 'start'; environment: Environment }
  | { type: 'terminate' };

export type FromFrame = { type: 'crashed'; message: string };

function mapNode(
  node: RemoteNodeSerialization,
  convert: (listener: unknown) => unknown,
): RemoteNodeSerialization {
  if (node.type !== NODE_TYPE_ELEMENT) return node;
  const { eventListeners, children } = node;
  return {
    ...node,
    eventListeners:
      eventListeners &&
      (Object.fromEntries(
        Object.entries(eventListeners).map(([name, fn]) => [name, convert(fn)]),
      ) as typeof eventListeners),
    children: children.map((child) => mapNode(child, convert)),
  };
}

export function mapListeners(
  records: readonly RemoteMutationRecord[],
  convert: (listener: unknown) => unknown,
): RemoteMutationRecord[] {
  return records.map((record): RemoteMutationRecord => {
    if (record[0] === MUTATION_TYPE_INSERT_CHILD) {
      return [record[0], record[1], mapNode(record[2], convert), record[3]];
    }
    if (
      record[0] === MUTATION_TYPE_UPDATE_PROPERTY &&
      record[4] === UPDATE_PROPERTY_TYPE_EVENT_LISTENER
    ) {
      const [type, id, name, listener, kind] = record;
      return [
        type,
        id,
        name,
        listener == null ? listener : convert(listener),
        kind,
      ];
    }
    return record;
  });
}
