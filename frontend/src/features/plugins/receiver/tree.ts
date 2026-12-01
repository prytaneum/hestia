import { checkElement, definitions, type Name, tagOf } from '@hestia/ui/host';
import {
  MUTATION_TYPE_INSERT_CHILD,
  MUTATION_TYPE_REMOVE_CHILD,
  MUTATION_TYPE_UPDATE_PROPERTY,
  MUTATION_TYPE_UPDATE_TEXT,
  NODE_TYPE_ELEMENT,
  NODE_TYPE_TEXT,
  type RemoteMutationRecord,
  type RemoteNodeSerialization,
  ROOT_ID,
  UPDATE_PROPERTY_TYPE_EVENT_LISTENER,
  UPDATE_PROPERTY_TYPE_PROPERTY,
} from '@remote-dom/core';

export const MAX_NODES = 5_000;
export const MAX_BATCH_BYTES = 256 * 1024;

export type Breach = 'nodes' | 'batch';

export interface TextNode {
  id: string;
  text: string;
}

export interface ElementNode {
  id: string;
  name: Name | undefined;
  props: Record<string, unknown>;
  events: Record<string, number>;
  children: RemoteChild[];
  drawn: boolean;
}

export type RemoteChild = TextNode | ElementNode;

type Check = { check(value: unknown): unknown };

export const isElement = (node: RemoteChild): node is ElementNode =>
  'children' in node;

const NAME_BY_TAG = new Map(
  (Object.keys(definitions) as Name[]).map((name) => [tagOf(name), name]),
);

const encoder = new TextEncoder();

/**
 * Walks the batch against the byte budget without recursing or serializing. A value JSON cannot carry (bigint,
 * function, symbol) is over budget, and a cyclic value spends the budget until it is.
 */
function withinBatch(records: readonly RemoteMutationRecord[]) {
  let left = MAX_BATCH_BYTES;
  const pending: unknown[] = [records];
  while (pending.length > 0) {
    const value = pending.pop();
    switch (typeof value) {
      case 'string':
        if (value.length > left) return false;
        left -= encoder.encode(value).byteLength + 2;
        break;
      case 'number':
      case 'boolean':
        left -= String(value).length;
        break;
      case 'undefined':
        break;
      case 'object': {
        if (value === null) {
          left -= 4;
          break;
        }
        const prototype = Object.getPrototypeOf(value);
        if (
          !Array.isArray(value) &&
          prototype !== Object.prototype &&
          prototype !== null
        ) {
          return false;
        }
        left -= 2;
        for (const key in value) {
          left -= key.length + 3;
          if (left < 0) return false;
          pending.push((value as Record<string, unknown>)[key]);
        }
        break;
      }
      default:
        return false;
    }
    if (left < 0) return false;
  }
  return true;
}

const countNodes = (node: RemoteNodeSerialization): number =>
  1 +
  (node.type === NODE_TYPE_ELEMENT
    ? node.children.reduce((sum, child) => sum + countNodes(child), 0)
    : 0);

const drawable = (node: ElementNode) =>
  node.name !== undefined && !checkElement(tagOf(node.name), node.props);

/**
 * Host mirror of one remote root. Plugin records are untrusted: anything off the
 * allowlist is dropped. Indices count every node sent, drawn or not, because
 * later records address that order.
 */
export class Tree {
  readonly children: RemoteChild[] = [];
  version = 0;
  focus: (() => string | undefined) | undefined;
  #refocus: string | undefined;
  readonly #nodes = new Map<string, RemoteChild>();
  readonly #parents = new Map<string, string>();
  readonly #listeners = new Set<() => void>();

  subscribe = (listener: () => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };

  takeRefocus() {
    const id = this.#refocus;
    this.#refocus = undefined;
    return id;
  }

  apply(records: readonly RemoteMutationRecord[]): Breach | undefined {
    if (!withinBatch(records)) return 'batch';
    const touched = new Set<ElementNode>();
    const held = this.focus?.();
    const lineage = held === undefined ? [] : this.#lineage(held);
    this.#refocus = undefined;
    for (const record of records) {
      if (this.#record(record, touched) === 'nodes') return 'nodes';
    }
    for (const node of touched) node.drawn = drawable(node);
    const kept = lineage.find((id) => this.#visible(id));
    if (kept !== held) this.#refocus = kept;
    this.version++;
    for (const listener of this.#listeners) listener();
  }

  #lineage(id: string) {
    const ids = [];
    for (
      let at: string | undefined = id;
      at !== undefined && at !== ROOT_ID;
      at = this.#parents.get(at)
    ) {
      ids.push(at);
    }
    ids.push(ROOT_ID);
    return ids;
  }

  #visible(id: string) {
    for (let at = id; at !== ROOT_ID; ) {
      const node = this.#nodes.get(at);
      const parent = this.#parents.get(at);
      if (!node || parent === undefined || !isElement(node) || !node.drawn) {
        return false;
      }
      at = parent;
    }
    return true;
  }

  #container(id: string) {
    if (id === ROOT_ID) return this.children;
    const node = this.#nodes.get(id);
    return node && isElement(node) ? node.children : undefined;
  }

  #record(record: RemoteMutationRecord, touched: Set<ElementNode>) {
    switch (record[0]) {
      case MUTATION_TYPE_INSERT_CHILD: {
        const [, parent, node, index] = record;
        const siblings = this.#container(parent);
        if (!siblings || this.#nodes.has(node.id)) return;
        if (this.#nodes.size + countNodes(node) > MAX_NODES) return 'nodes';
        const built = this.#build(node, parent, touched);
        if (built) siblings.splice(Math.min(index, siblings.length), 0, built);
        return;
      }
      case MUTATION_TYPE_REMOVE_CHILD: {
        const [, parent, index] = record;
        const [removed] = this.#container(parent)?.splice(index, 1) ?? [];
        if (removed) this.#forget(removed);
        return;
      }
      case MUTATION_TYPE_UPDATE_TEXT: {
        const node = this.#nodes.get(record[1]);
        if (node && !isElement(node)) node.text = record[2];
        return;
      }
      case MUTATION_TYPE_UPDATE_PROPERTY: {
        const node = this.#nodes.get(record[1]);
        if (!node || !isElement(node)) return;
        const [, , key, value, kind] = record;
        if (kind === UPDATE_PROPERTY_TYPE_EVENT_LISTENER) {
          this.#listen(node, key, value);
        } else if (
          kind === undefined ||
          kind === UPDATE_PROPERTY_TYPE_PROPERTY
        ) {
          this.#set(node, key, value);
          touched.add(node);
        }
      }
    }
  }

  #build(
    node: RemoteNodeSerialization,
    parent: string,
    touched: Set<ElementNode>,
  ): RemoteChild | undefined {
    if (this.#nodes.has(node.id)) return;
    this.#parents.set(node.id, parent);
    if (node.type !== NODE_TYPE_ELEMENT) {
      const text = {
        id: node.id,
        text: node.type === NODE_TYPE_TEXT ? node.data : '',
      };
      this.#nodes.set(node.id, text);
      return text;
    }
    const element: ElementNode = {
      id: node.id,
      name: NAME_BY_TAG.get(node.element),
      props: {},
      events: {},
      children: [],
      drawn: false,
    };
    this.#nodes.set(node.id, element);
    for (const [key, value] of Object.entries(node.properties ?? {})) {
      this.#set(element, key, value);
    }
    for (const [event, id] of Object.entries(node.eventListeners ?? {})) {
      this.#listen(element, event, id);
    }
    for (const child of node.children) {
      const built = this.#build(child, node.id, touched);
      if (built) element.children.push(built);
    }
    touched.add(element);
    return element;
  }

  #set(node: ElementNode, key: string, value: unknown) {
    if (node.name === undefined) return;
    const props: Readonly<Record<string, Check>> = definitions[node.name].props;
    if (!Object.hasOwn(props, key)) return;
    if (value === undefined) delete node.props[key];
    else if (!props[key].check(value)) node.props[key] = value;
  }

  #listen(node: ElementNode, event: string, id: unknown) {
    if (node.name === undefined) return;
    if (!Object.hasOwn(definitions[node.name].events, event)) return;
    if (typeof id === 'number') node.events[event] = id;
    else delete node.events[event];
  }

  #forget(node: RemoteChild) {
    const stack = [node];
    for (let next = stack.pop(); next; next = stack.pop()) {
      this.#nodes.delete(next.id);
      this.#parents.delete(next.id);
      if (isElement(next)) stack.push(...next.children);
    }
  }
}
