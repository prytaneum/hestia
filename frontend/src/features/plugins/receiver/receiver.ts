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
import { Bridge } from '../bridge';
import { liveDaemon, type PluginDaemon } from '../daemon';
import type { FrameHost, Unsubscribe } from '../frame-host';
import { type Breach, Tree } from './tree';

const log = logger('plugin-ui');

export type Failure = { kind: 'limit'; breach: Breach } | { kind: 'module' };

export interface RemoteRoot {
  readonly tree: Tree;
  failure: Failure | undefined;
}

export class Receiver {
  refused = false;
  version = 0;
  readonly #roots = new Map<string, RemoteRoot>();
  readonly #renders = new Map<
    string,
    { kind: Contribution; contribution: string; entry: Entry | null }
  >();
  readonly #listeners = new Set<() => void>();
  readonly #actions = new Map<
    number,
    { resolve: () => void; reject: (failure: Error) => void }
  >();
  readonly #stop: Unsubscribe;
  readonly #bridge: Bridge;
  #queued: (() => void)[] = [];
  #nextCall = 0;
  #gate: ReturnType<typeof gateWorker>;
  #welcomed = false;

  constructor(
    private readonly host: FrameHost,
    private readonly plugin: string,
    private readonly ours: Hello = hostHello(),
    daemon: PluginDaemon = liveDaemon,
    navigate: (path: string) => boolean = () => false,
  ) {
    this.#gate = this.#newGate();
    this.#bridge = new Bridge(
      host,
      plugin,
      daemon,
      (root) => {
        const render = this.#renders.get(root);
        return render && (render.entry?.id ?? null);
      },
      navigate,
    );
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
    this.#renders.set(id, { kind, contribution, entry });
    this.#draw(id);
  }

  /** Runs the module's handler for a contributed action once the module has said hello. */
  act(id: string, entry: Entry | null): Promise<void> {
    return new Promise((resolve, reject) => {
      const call = this.#nextCall++;
      this.#actions.set(call, { resolve, reject });
      const send = () => this.host.post({ type: 'action', call, id, entry });
      if (this.#welcomed) send();
      else this.#queued.push(send);
    });
  }

  remount() {
    this.#bridge.reset();
    this.#abandonActions();
    this.#welcomed = false;
    this.#gate = this.#newGate();
    for (const id of this.#renders.keys()) this.#draw(id);
  }

  unmount(id: string) {
    this.#renders.delete(id);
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
    this.#bridge.close();
    this.#abandonActions();
    this.#roots.clear();
    this.#renders.clear();
    this.#listeners.clear();
  }

  #abandonActions() {
    this.#queued = [];
    for (const pending of this.#actions.values()) {
      pending.reject(new Error('the plugin was restarted'));
    }
    this.#actions.clear();
  }

  #newGate() {
    return gateWorker(this.ours, (root) => this.#roots.has(root));
  }

  #draw(id: string) {
    const render = this.#renders.get(id);
    if (!render) return;
    const root: RemoteRoot = { tree: new Tree(), failure: undefined };
    root.tree.subscribe(() => this.#changed());
    this.#roots.set(id, root);
    this.host.post({
      type: 'render',
      root: id,
      kind: render.kind,
      id: render.contribution,
      entry: render.entry,
    });
    this.#changed();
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
    if (this.#welcomed && this.#bridge.handle(message)) return;
    switch (message.type) {
      case 'hello': {
        const verdict = this.#gate.hello(message.hello);
        if (verdict?.ok) {
          this.#welcomed = true;
          for (const send of this.#queued.splice(0)) send();
        }
        if (!verdict || verdict.ok) return;
        log.warn(
          { plugin: this.plugin, reason: verdict.reason },
          'hello refused',
        );
        this.refused = true;
        this.#abandonActions();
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
      case 'done': {
        const pending = this.#actions.get(message.call);
        this.#actions.delete(message.call);
        if (message.error === undefined) pending?.resolve();
        else pending?.reject(new Error(message.error));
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
