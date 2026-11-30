import {
  MUTATION_TYPE_INSERT_CHILD,
  MUTATION_TYPE_REMOVE_CHILD,
  MUTATION_TYPE_UPDATE_PROPERTY,
  NODE_TYPE_ELEMENT,
  type RemoteMutationRecord,
  type RemoteNodeSerialization,
  UPDATE_PROPERTY_TYPE_EVENT_LISTENER,
} from '@remote-dom/core';
import { mapRecord } from './protocol';

type Listener = (...args: unknown[]) => unknown;

export type Tree = ReturnType<ReturnType<typeof createListeners>['tree']>;

/** The listeners a module's trees hold, by the id the host calls them with. */
export function createListeners() {
  const functions = new Map<number, Listener>();
  let next = 0;

  return {
    invoke: (id: number, args: unknown[]) => void functions.get(id)?.(...args),

    /** Follows one rendered tree as the host's receiver does, so an id lives only as long as its node. */
    tree() {
      const owned = new Map<string, Map<string, number>>();
      const children = new Map<string, string[]>();

      const forget = (node: string, only?: string) => {
        const events = owned.get(node);
        if (!events) return;
        for (const event of only === undefined ? [...events.keys()] : [only]) {
          const id = events.get(event);
          if (id !== undefined) functions.delete(id);
          events.delete(event);
        }
      };

      const release = (node: string) => {
        const stack = [node];
        for (let id = stack.pop(); id !== undefined; id = stack.pop()) {
          forget(id);
          owned.delete(id);
          stack.push(...(children.get(id) ?? []));
          children.delete(id);
        }
      };

      const adopt = (
        parent: string,
        node: RemoteNodeSerialization,
        index: number,
      ) => {
        const siblings = children.get(parent) ?? [];
        siblings.splice(index, 0, node.id);
        children.set(parent, siblings);
        const stack = [node];
        for (let n = stack.pop(); n; n = stack.pop()) {
          if (n.type !== NODE_TYPE_ELEMENT) continue;
          children.set(
            n.id,
            n.children.map((child) => child.id),
          );
          stack.push(...n.children);
        }
      };

      const bind = (listener: unknown, node: string, event: string) => {
        const events = owned.get(node) ?? new Map<string, number>();
        owned.set(node, events);
        const id = events.get(event) ?? next++;
        events.set(event, id);
        functions.set(id, listener as Listener);
        return id;
      };

      const settle = (record: RemoteMutationRecord) => {
        if (record[0] === MUTATION_TYPE_INSERT_CHILD) {
          adopt(record[1], record[2], record[3]);
        } else if (record[0] === MUTATION_TYPE_REMOVE_CHILD) {
          const [removed] = children.get(record[1])?.splice(record[2], 1) ?? [];
          if (removed !== undefined) release(removed);
        } else if (
          record[0] === MUTATION_TYPE_UPDATE_PROPERTY &&
          record[4] === UPDATE_PROPERTY_TYPE_EVENT_LISTENER &&
          record[3] == null
        ) {
          forget(record[1], record[2]);
        }
      };

      return {
        translate: (records: readonly RemoteMutationRecord[]) =>
          records.map((record) => {
            const mapped = mapRecord(record, bind);
            settle(record);
            return mapped;
          }),
        dispose() {
          for (const node of [...owned.keys()]) forget(node);
        },
      };
    },
  };
}
