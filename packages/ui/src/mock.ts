import { RemoteReceiver } from '@remote-dom/core/receivers';
import { table } from './api/table';
import { ROOT_TAG } from './elements';
import {
  checkElement,
  connectWorker,
  type Entry,
  type Environment,
  type Fetched,
  type FetchRequest,
  GESTURE_MS,
  hostHello,
  type WorkerHandlers,
} from './host';
import type { Plugin } from './plugin';
import { run } from './runtime';
import { fromBase64 } from './wire/codec';

export interface Script {
  environment?: Partial<Environment>;
  call?(interfaceName: string, name: string, args: unknown[]): unknown;
  request?(root: string | null, name: string, args: unknown): unknown;
  run?(command: string, args: unknown): unknown;
  /** Whether the host would honour a `navigate` to `path`; the mock adds the press rule. */
  navigate?(path: string): boolean;
  fetch?(request: FetchRequest): Fetched | Promise<Fetched>;
}

export interface Node {
  type: number;
  element?: string;
  data?: string;
  properties?: Record<string, unknown>;
  eventListeners?: Record<string, (detail: unknown) => void>;
  children?: Node[];
}

export interface View {
  text(): string;
  find(element: string): Node | undefined;
  fire(element: string, event: string, detail?: unknown): void;
  /** Resolves after the module next changes the view. */
  changed(): Promise<void>;
}

export interface Mock {
  /** What the host would have refused: an element off the allowlist, a property failing its schema, a hello. */
  readonly issues: readonly string[];
  render(kind: 'page' | 'widget', id: string, entry?: Entry): Promise<View>;
  act(id: string, entry?: Entry): Promise<void>;
  /** Delivers `event` to every subscription of a topic the module made. */
  emit(interfaceName: string, event: unknown): void;
  /** The paths the host honoured a `navigate` to. */
  readonly navigations: readonly string[];
  end(): void;
}

const REQUEST_BODY_MAX = 256 << 10;
const ANSWER_BODY_MAX = 10 << 20;

const ENVIRONMENT: Environment = {
  appearance: 'light',
  locale: 'en',
  direction: 'ltr',
  messages: {},
  fallback: { locale: 'en', messages: {} },
};

const unscripted = (what: string) => () => {
  throw new Error(`the script answers no ${what}`);
};

const isPairs = (value: unknown) =>
  Array.isArray(value) &&
  value.every(
    (pair) =>
      Array.isArray(pair) &&
      pair.length === 2 &&
      pair.every((part) => typeof part === 'string'),
  );

function checkedAnswer(answer: Fetched): Fetched {
  const body =
    typeof answer?.body === 'string' ? fromBase64(answer.body) : undefined;
  if (
    !Number.isInteger(answer?.status) ||
    !isPairs(answer.headers) ||
    !body ||
    body.length > ANSWER_BODY_MAX
  ) {
    throw new Error(
      'the script answers a fetch with no integer status, header pairs or base64 body of at most 10 MiB',
    );
  }
  return answer;
}

function textOf(node: Node): string {
  return node.type === 3
    ? (node.data ?? '')
    : (node.children ?? []).map(textOf).join('');
}

function find(node: Node, element: string): Node | undefined {
  if (node.element === element) return node;
  for (const child of node.children ?? []) {
    const found = find(child, element);
    if (found) return found;
  }
}

function issuesIn(node: Node, found: Set<string>) {
  if (node.element !== undefined && node.element !== ROOT_TAG) {
    const issue = checkElement(node.element, node.properties ?? {});
    if (issue) {
      found.add(
        `${node.element}${issue.path ? `.${issue.path}` : ''}: ${issue.reason}`,
      );
    }
  }
  for (const child of node.children ?? []) issuesIn(child, found);
}

/** Runs the module against a scripted host that enforces the schemas the real host does. */
export function mockHost(plugin: Plugin, script: Script = {}): Mock {
  const { port1, port2 } = new MessageChannel();
  const environment = { ...ENVIRONMENT, ...script.environment };
  const issues = new Set<string>();
  const receivers = new Map<string, RemoteReceiver>();
  const waiting = new Map<string, ((failure?: string) => void)[]>();
  const failedRoots = new Set<string>();
  const navigations: string[] = [];
  const subscribers = new Map<string, Set<(event: unknown) => void>>();
  const settled = new Map<number, (error?: string) => void>();
  let next = 0;
  let pressed = Number.NEGATIVE_INFINITY;

  const handlers: WorkerHandlers = {
    hello: (_, verdict) => verdict.ok || issues.add(verdict.reason),
    mutate(root, records) {
      const receiver = receivers.get(root) ?? new RemoteReceiver();
      receivers.set(root, receiver);
      receiver.connection.mutate(records);
      issuesIn(receiver.root as unknown as Node, issues);
      for (const resume of waiting.get(root)?.splice(0) ?? []) resume();
    },
    call: async (...args) => (script.call ?? unscripted('call'))(...args),
    request: async (...args) =>
      (script.request ?? unscripted('request'))(...args),
    run: async (...args) => (script.run ?? unscripted('command'))(...args),
    async navigate(path) {
      const pressing =
        Date.now() - pressed < GESTURE_MS &&
        [...receivers.keys()].some((root) => !failedRoots.has(root));
      if (!pressing || !script.navigate?.(path)) throw { tag: 'denied' };
      navigations.push(path);
      return null;
    },
    async fetch(request) {
      const body = fromBase64(request.body);
      if (!body || body.length > REQUEST_BODY_MAX) throw { tag: 'invalid' };
      return checkedAnswer(
        await (script.fetch ?? unscripted('fetch'))(request),
      );
    },
    subscribe(interfaceName, deliver) {
      const set = subscribers.get(interfaceName) ?? new Set();
      subscribers.set(interfaceName, set);
      set.add(deliver);
      return () => void set.delete(deliver);
    },
    failed(root, reason) {
      issues.add(`${root}: ${reason}`);
      failedRoots.add(root);
      for (const settle of waiting.get(root)?.splice(0) ?? []) settle(reason);
    },
    done: (call, error) => settled.get(call)?.(error),
    pong: () => {},
  };
  const link = connectWorker(port1, handlers, hostHello(table.versions ?? {}));
  const stop = run(plugin, port2, environment);

  const changed = (root: string) =>
    new Promise<void>((resolve, reject) =>
      waiting.set(root, [
        ...(waiting.get(root) ?? []),
        (failure) =>
          failure === undefined ? resolve() : reject(new Error(failure)),
      ]),
    );

  return {
    get issues() {
      return [...issues];
    },
    get navigations() {
      return [...navigations];
    },
    async render(kind, id, entry) {
      const root = `root-${next++}`;
      const first = changed(root);
      link.render(root, kind, id, entry ?? null);
      await first;
      const view = (): Node => receivers.get(root)?.root as unknown as Node;
      return {
        text: () => textOf(view()),
        find: (element) => find(view(), element),
        fire(element, event, detail) {
          const listener = find(view(), element)?.eventListeners?.[event];
          if (!listener) {
            throw new Error(`no <${element}> listens for '${event}'`);
          }
          pressed = Date.now();
          listener(detail);
        },
        changed: () => changed(root),
      };
    },
    act(id, entry) {
      const call = next++;
      return new Promise<void>((resolve, reject) => {
        settled.set(call, (error) =>
          error === undefined ? resolve() : reject(new Error(error)),
        );
        link.action(call, id, entry ?? null);
      });
    },
    emit(interfaceName, event) {
      for (const deliver of subscribers.get(interfaceName) ?? [])
        deliver(event);
    },
    end() {
      stop();
      link.close();
    },
  };
}
