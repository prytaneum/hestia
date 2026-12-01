import {
  type Contribution,
  type Entry,
  type Environment,
  gateWorker,
  type Hello,
  hostHello,
  parseWorkerMessage,
} from '@hestia/ui/host';
import { logger } from '@/lib/log';
import type { FrameHost, Unsubscribe } from '../frame-host';
import { type Breach, Tree } from './tree';

const log = logger('plugin-ui');

export type Failure = { kind: 'limit'; breach: Breach } | { kind: 'module' };

export interface RemoteRoot {
  readonly tree: Tree;
  failure: Failure | undefined;
}

/** Keeps one tree per root from what one plugin's frame sends, behind one verdict on the frame's hello. */
export class Receiver {
  refused = false;
  version = 0;
  readonly #roots = new Map<string, RemoteRoot>();
  readonly #listeners = new Set<() => void>();
  readonly #stop: Unsubscribe;
  readonly #gate: ReturnType<typeof gateWorker>;

  constructor(
    private readonly host: FrameHost,
    private readonly plugin: string,
    ours: Hello = hostHello(),
  ) {
    this.#gate = gateWorker(ours, (root) => this.#roots.has(root));
    this.#stop = host.onMessage((raw) => this.#receive(raw));
  }

  subscribe = (listener: () => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };

  root(id: string) {
    return this.#roots.get(id);
  }

  mount(
    id: string,
    kind: Contribution,
    contribution: string,
    entry: Entry | null,
  ) {
    this.unmount(id);
    const root: RemoteRoot = { tree: new Tree(), failure: undefined };
    root.tree.subscribe(() => this.#changed());
    this.#roots.set(id, root);
    this.host.post({ type: 'render', root: id, kind, id: contribution, entry });
    this.#changed();
  }

  unmount(id: string) {
    if (!this.#roots.delete(id)) return;
    this.host.post({ type: 'unmount', root: id });
    this.#changed();
  }

  invoke(listener: number, detail: unknown) {
    this.host.post({ type: 'fn', id: listener, args: [detail] });
  }

  environment(environment: Environment) {
    this.host.post({ type: 'environment', environment });
  }

  close() {
    this.#stop();
    this.#roots.clear();
    this.#listeners.clear();
  }

  #changed() {
    this.version++;
    for (const listener of this.#listeners) listener();
  }

  #fail(id: string, root: RemoteRoot, failure: Failure) {
    log.warn({ plugin: this.plugin, root: id, ...failure }, 'root closed');
    root.failure = failure;
    this.host.post({ type: 'unmount', root: id });
    this.#changed();
  }

  #receive(raw: unknown) {
    const message = parseWorkerMessage(raw);
    if (!message) return;
    switch (message.type) {
      case 'hello': {
        const verdict = this.#gate.hello(message.hello);
        if (!verdict || verdict.ok) return;
        log.warn(
          { plugin: this.plugin, reason: verdict.reason },
          'hello refused',
        );
        this.refused = true;
        this.#changed();
        return;
      }
      case 'mutate': {
        const root = this.#roots.get(message.root);
        if (!root || root.failure || !this.#gate.admits(message.root)) return;
        const breach = root.tree.apply(message.records);
        if (breach) this.#fail(message.root, root, { kind: 'limit', breach });
        return;
      }
      case 'failed': {
        const root = this.#roots.get(message.root);
        if (root && !root.failure && this.#gate.admits(message.root))
          this.#fail(message.root, root, { kind: 'module' });
      }
    }
  }
}
