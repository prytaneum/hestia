import {
  MUTATION_TYPE_INSERT_CHILD,
  MUTATION_TYPE_REMOVE_CHILD,
  MUTATION_TYPE_UPDATE_PROPERTY,
  MUTATION_TYPE_UPDATE_TEXT,
  NODE_TYPE_COMMENT,
  NODE_TYPE_ELEMENT,
  NODE_TYPE_TEXT,
  UPDATE_PROPERTY_TYPE_ATTRIBUTE,
  UPDATE_PROPERTY_TYPE_EVENT_LISTENER,
  UPDATE_PROPERTY_TYPE_PROPERTY,
} from '@remote-dom/core';
import type { FromWorker } from '../shared/protocol';

type Loose = Record<string, unknown>;
const isObject = (v: unknown): v is Loose =>
  typeof v === 'object' && v !== null && !Array.isArray(v);
const isText = (v: unknown): v is string => typeof v === 'string';
export const isId = (v: unknown): v is number => Number.isSafeInteger(v);
const isIndex = (v: unknown): v is number => isId(v) && v >= 0;
export const isHeaders = (v: unknown) =>
  Array.isArray(v) &&
  v.every(
    (pair) => Array.isArray(pair) && pair.length === 2 && pair.every(isText),
  );

// The worker's tree is untrusted and recursed over, so a node deeper than this is refused.
const MAX_DEPTH = 64;

function isNode(node: unknown, depth: number): boolean {
  if (!isObject(node) || !isText(node.id) || depth > MAX_DEPTH) return false;
  if (node.type === NODE_TYPE_TEXT || node.type === NODE_TYPE_COMMENT) {
    return isText(node.data);
  }
  return (
    node.type === NODE_TYPE_ELEMENT &&
    isText(node.element) &&
    Array.isArray(node.children) &&
    node.children.every((child) => isNode(child, depth + 1)) &&
    (node.properties === undefined || isObject(node.properties)) &&
    (node.attributes === undefined ||
      (isObject(node.attributes) &&
        Object.values(node.attributes).every(isText))) &&
    (node.eventListeners === undefined ||
      (isObject(node.eventListeners) &&
        Object.values(node.eventListeners).every(isId)))
  );
}

function isRecord(record: unknown): boolean {
  if (!Array.isArray(record)) return false;
  const [type, id, a, b, kind] = record;
  if (!isText(id)) return false;
  switch (type) {
    case MUTATION_TYPE_INSERT_CHILD:
      return isNode(a, 0) && isIndex(b);
    case MUTATION_TYPE_REMOVE_CHILD:
      return isIndex(a);
    case MUTATION_TYPE_UPDATE_TEXT:
      return isText(a);
    case MUTATION_TYPE_UPDATE_PROPERTY:
      if (!isText(a)) return false;
      if (kind === UPDATE_PROPERTY_TYPE_EVENT_LISTENER) {
        return b == null || isId(b);
      }
      return (
        kind === undefined ||
        kind === UPDATE_PROPERTY_TYPE_PROPERTY ||
        kind === UPDATE_PROPERTY_TYPE_ATTRIBUTE
      );
    default:
      return false;
  }
}

function isMessage(data: Loose): boolean {
  switch (data.type) {
    case 'hello':
      return (
        isObject(data.hello) &&
        isText(data.hello.ui) &&
        isObject(data.hello.packages) &&
        Object.values(data.hello.packages).every(isText)
      );
    case 'mutate':
      return (
        isText(data.root) &&
        Array.isArray(data.records) &&
        data.records.every(isRecord)
      );
    case 'call':
      return (
        isId(data.call) &&
        isText(data.interface) &&
        isText(data.function) &&
        Array.isArray(data.args)
      );
    case 'subscribe':
      return isId(data.sub) && isText(data.interface);
    case 'unsubscribe':
      return isId(data.sub);
    case 'request':
      return (
        isId(data.call) &&
        (data.root === null || isText(data.root)) &&
        isText(data.name)
      );
    case 'run':
      return isId(data.call) && isText(data.command);
    case 'navigate':
      return isId(data.call) && isText(data.path);
    case 'fetch':
      return (
        isId(data.call) &&
        isObject(data.request) &&
        isText(data.request.method) &&
        isText(data.request.url) &&
        isText(data.request.body) &&
        isHeaders(data.request.headers)
      );
    case 'done':
      return (
        isId(data.call) && (data.error === undefined || isText(data.error))
      );
    case 'console':
      return (
        (data.level === 'debug' ||
          data.level === 'info' ||
          data.level === 'warn' ||
          data.level === 'error') &&
        isText(data.text)
      );
    case 'failed':
      return isText(data.root) && isText(data.reason);
    case 'pong':
      return true;
    default:
      return false;
  }
}

export function parse(data: unknown): FromWorker | undefined {
  return isObject(data) && isMessage(data) ? (data as FromWorker) : undefined;
}
