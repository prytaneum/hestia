import type { RemoteMutationRecord } from '@remote-dom/core';
import { type Definition, definitions, tagOf } from './definitions';
import { toWire } from './error';
import {
  type Entry,
  type Environment,
  type FromWorker,
  type Hello,
  mapListeners,
  type ToWorker,
} from './protocol';
import { type Issue, shape } from './schema';

export { accept as acceptHello, hello as helloOfHost } from './hello';
export type {
  Catalogue,
  Contribution,
  Entry,
  Environment,
  Hello,
} from './protocol';
export type { Issue } from './schema';

export const elements: Readonly<Record<string, Definition>> =
  Object.fromEntries(
    Object.entries(definitions).map(([name, definition]) => [
      tagOf(name),
      definition,
    ]),
  );

export function checkElement(
  tag: string,
  properties: Record<string, unknown>,
): Issue | undefined {
  const definition = elements[tag];
  if (!definition) return { path: '', reason: 'not an allowed element' };
  return shape(definition.props).check(properties);
}

export interface WorkerHandlers {
  hello(hello: Hello): void;
  mutate(root: string, records: RemoteMutationRecord[]): void;
  call(interfaceName: string, name: string, args: unknown[]): Promise<unknown>;
  subscribe(
    interfaceName: string,
    deliver: (event: unknown) => void,
  ): () => void;
  failed(root: string, reason: string): void;
  done(call: number, error?: string): void;
  pong(): void;
}

export interface WorkerLink {
  render(
    root: string,
    kind: 'page' | 'widget',
    id: string,
    entry: Entry | null,
  ): void;
  unmount(root: string): void;
  action(call: number, id: string, entry: Entry | null): void;
  environment(environment: Environment): void;
  ping(): void;
  close(): void;
}

type Loose = Record<string, unknown>;
const isObject = (v: unknown): v is Loose =>
  typeof v === 'object' && v !== null && !Array.isArray(v);
const isText = (v: unknown): v is string => typeof v === 'string';
const isId = (v: unknown): v is number => Number.isSafeInteger(v);

function parse(data: unknown): FromWorker | undefined {
  if (!isObject(data)) return undefined;
  const valid = (() => {
    switch (data.type) {
      case 'hello':
        return (
          isObject(data.hello) &&
          isText(data.hello.ui) &&
          isObject(data.hello.packages) &&
          Object.values(data.hello.packages).every(isText)
        );
      case 'mutate':
        return isText(data.root) && Array.isArray(data.records);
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
      case 'done':
        return (
          isId(data.call) && (data.error === undefined || isText(data.error))
        );
      case 'failed':
        return isText(data.root) && isText(data.reason);
      case 'pong':
        return true;
      default:
        return false;
    }
  })();
  return valid ? (data as unknown as FromWorker) : undefined;
}

/** The host end of a worker's bridge port; a message that is not one of the protocol's is dropped. */
export function connectWorker(
  port: MessagePort,
  handlers: WorkerHandlers,
): WorkerLink {
  const send = (message: ToWorker) => port.postMessage(message);
  const subscriptions = new Map<number, () => void>();

  const receive = (message: FromWorker) => {
    switch (message.type) {
      case 'hello':
        return handlers.hello(message.hello);
      case 'mutate':
        return handlers.mutate(
          message.root,
          mapListeners(message.records, (id) =>
            isId(id)
              ? (...args: unknown[]) => send({ type: 'fn', id, args })
              : undefined,
          ),
        );
      case 'call':
        return void handlers
          .call(message.interface, message.function, message.args)
          .then(
            (value) =>
              send({ type: 'reply', call: message.call, ok: true, value }),
            (failure) =>
              send({
                type: 'reply',
                call: message.call,
                ok: false,
                error: toWire(failure),
              }),
          );
      case 'subscribe':
        if (subscriptions.has(message.sub)) return;
        return void subscriptions.set(
          message.sub,
          handlers.subscribe(message.interface, (event) =>
            send({ type: 'event', sub: message.sub, event }),
          ),
        );
      case 'unsubscribe':
        subscriptions.get(message.sub)?.();
        return void subscriptions.delete(message.sub);
      case 'done':
        return handlers.done(message.call, message.error);
      case 'failed':
        return handlers.failed(message.root, message.reason);
      case 'pong':
        return handlers.pong();
    }
  };

  port.onmessage = ({ data }) => {
    const message = parse(data);
    if (message) receive(message);
  };

  return {
    render: (root, kind, id, entry) =>
      send({ type: 'render', root, kind, id, entry }),
    unmount: (root) => send({ type: 'unmount', root }),
    action: (call, id, entry) => send({ type: 'action', call, id, entry }),
    environment: (environment) => send({ type: 'environment', environment }),
    ping: () => send({ type: 'ping' }),
    close() {
      for (const stop of subscriptions.values()) stop();
      subscriptions.clear();
      port.close();
    },
  };
}
