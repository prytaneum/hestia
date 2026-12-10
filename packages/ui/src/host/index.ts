import type { RemoteMutationRecord } from '@remote-dom/core';
import { table } from '../api/table';
import { type Definition, definitions, tagOf } from '../shared/definitions';
import { toWire } from '../shared/error';
import { gate, hello as hostHello, type Verdict } from '../shared/hello';
import {
  type ConsoleLevel,
  type Entry,
  type Environment,
  type FetchRequest,
  type FromWorker,
  type Hello,
  mapRecord,
  type ToWorker,
} from '../shared/protocol';
import { type Issue, shape } from '../shared/schema';
import { isId, parse } from './inbound';

export { clip as clipConsoleText, LINE_BYTES } from '../shared/console';
export type { Handlers, Name } from '../shared/definitions';
export { definitions, handlerOf, tagOf } from '../shared/definitions';
export type { Verdict } from '../shared/hello';
export { gate as gateWorker, hello as hostHello } from '../shared/hello';
export type {
  Catalogue,
  ConsoleLevel,
  Contribution,
  Entry,
  Environment,
  Fetched,
  FetchRequest,
  FromFrame,
  FromWorker,
  Hello,
  ToFrame,
  ToWorker,
} from '../shared/protocol';
export type { Infer, Issue } from '../shared/schema';
export { parse as parseWorkerMessage } from './inbound';

/** How long after a press on a drawn element the host still honours the module's `navigate`. */
export const GESTURE_MS = 5000;

/** Seconds a call of a generated function may take: what the daemon's table says it waits. */
export const callTimeout = (
  interfaceName: string,
  name: string,
): number | undefined =>
  table.functions.find(
    (fn) => fn.interface === interfaceName && fn.name === name,
  )?.timeout;

const elements: Readonly<Record<string, Definition>> = Object.fromEntries(
  Object.entries(definitions).map(([name, definition]) => [
    tagOf(name),
    definition,
  ]),
);

export function checkElement(
  tag: string,
  properties: Record<string, unknown>,
): Issue | undefined {
  if (!Object.hasOwn(elements, tag)) {
    return { path: '', reason: 'not an allowed element' };
  }
  return shape(elements[tag].props).check(properties);
}

export interface WorkerHandlers {
  hello(hello: Hello, verdict: Verdict): void;
  mutate(root: string, records: RemoteMutationRecord[]): void;
  call(interfaceName: string, name: string, args: unknown[]): Promise<unknown>;
  request(root: string | null, name: string, args: unknown): Promise<unknown>;
  run(command: string, args: unknown): Promise<unknown>;
  navigate(path: string): Promise<unknown>;
  fetch(request: FetchRequest): Promise<unknown>;
  subscribe(
    interfaceName: string,
    deliver: (event: unknown) => void,
  ): () => void;
  failed(root: string, reason: string): void;
  done(call: number, error?: string): void;
  pong(): void;
  console?(level: ConsoleLevel, text: string): void;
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

/** The host end of a worker's bridge port. */
export function connectWorker(
  port: MessagePort,
  handlers: WorkerHandlers,
  ours: Hello = hostHello(),
): WorkerLink {
  const send = (message: ToWorker) => port.postMessage(message);
  const answer = (call: number, outcome: Promise<unknown>) =>
    void outcome.then(
      (value) => send({ type: 'reply', call, ok: true, value }),
      (failure) =>
        send({ type: 'reply', call, ok: false, error: toWire(failure) }),
    );
  const subscriptions = new Map<number, () => void>();
  const roots = new Set<string>();
  const calls = new Set<number>();
  const admitted = gate(ours, (root) => roots.has(root));

  const receive = (message: FromWorker) => {
    switch (message.type) {
      case 'hello': {
        const verdict = admitted.hello(message.hello);
        return verdict && handlers.hello(message.hello, verdict);
      }
      case 'mutate':
        if (!admitted.admits(message.root)) return;
        return handlers.mutate(
          message.root,
          message.records.map((record) =>
            mapRecord(record, (id) =>
              isId(id)
                ? (...args: unknown[]) => send({ type: 'fn', id, args })
                : undefined,
            ),
          ),
        );
      case 'call':
        return answer(
          message.call,
          handlers.call(message.interface, message.function, message.args),
        );
      case 'request':
        return answer(
          message.call,
          handlers.request(message.root, message.name, message.args),
        );
      case 'run':
        return answer(
          message.call,
          handlers.run(message.command, message.args),
        );
      case 'navigate':
        return answer(message.call, handlers.navigate(message.path));
      case 'fetch':
        return answer(message.call, handlers.fetch(message.request));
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
        if (!calls.delete(message.call)) return;
        return handlers.done(message.call, message.error);
      case 'failed':
        if (!admitted.admits(message.root)) return;
        return handlers.failed(message.root, message.reason);
      case 'pong':
        return handlers.pong();
      case 'console':
        return handlers.console?.(message.level, message.text);
    }
  };

  port.onmessage = ({ data }) => {
    const message = parse(data);
    if (message) receive(message);
  };

  return {
    render(root, kind, id, entry) {
      roots.add(root);
      send({ type: 'render', root, kind, id, entry });
    },
    unmount(root) {
      roots.delete(root);
      send({ type: 'unmount', root });
    },
    action(call, id, entry) {
      calls.add(call);
      send({ type: 'action', call, id, entry });
    },
    environment: (environment) => send({ type: 'environment', environment }),
    ping: () => send({ type: 'ping' }),
    close() {
      for (const stop of subscriptions.values()) stop();
      subscriptions.clear();
      port.close();
    },
  };
}
