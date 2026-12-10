import {
  type Contribution,
  type Entry,
  type Environment,
  GESTURE_MS,
  gateWorker,
  type Hello,
  hostHello,
  parseWorkerMessage,
} from '@hestia/ui/host';
import { logger } from '@/lib/log';
import { Bridge } from '../frame/bridge';
import { liveDaemon, type PluginDaemon } from '../frame/daemon';
import { joinPage } from '../frame/document';
import { NOTHING_SERVED, type Served } from '../frame/frame';
import type { FrameHost, Unsubscribe } from '../frame/frame-host';
import { type Breach, Tree } from './tree';

const log = logger('plugin-ui');

const UNSUPPORTED = 'the plugin cannot run on this version of Hestia';

interface PendingAction {
  resolve: () => void;
  reject: (failure: Error) => void;
  send: () => void;
  sent: boolean;
}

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
  readonly #actions = new Map<number, PendingAction>();
  readonly #stop: Unsubscribe;
  readonly #bridge: Bridge;
  #nextCall = 0;
  #gate: ReturnType<typeof gateWorker>;
  #welcomed = false;
  #pressed = Number.NEGATIVE_INFINITY;

  constructor(
    private readonly host: FrameHost,
    readonly plugin: string,
    private readonly ours: Hello = hostHello(),
    private readonly daemon: PluginDaemon = liveDaemon,
    navigate: (path: string) => boolean = () => false,
    private readonly servedBy: () => Served = () => NOTHING_SERVED,
  ) {
    this.#gate = this.#newGate();
    this.#bridge = new Bridge(
      host,
      plugin,
      this.daemon,
      (root) => {
        const render = this.#renders.get(root);
        return render && (render.entry?.id ?? null);
      },
      (path) => this.#pressing() && navigate(path),
    );
    this.#stop = host.onMessage((raw) => this.#receive(raw));
  }

  get digest(): string {
    return this.host.digest;
  }

  get served(): Served {
    return this.servedBy();
  }

  join(frame: HTMLIFrameElement, onRefused: () => void): () => void {
    return joinPage(frame, this.plugin, this.daemon, onRefused, this.ours);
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
      if (this.refused) {
        reject(new Error(UNSUPPORTED));
        return;
      }
      const call = this.#nextCall++;
      const pending: PendingAction = {
        resolve,
        reject,
        sent: false,
        send: () => {
          pending.sent = true;
          this.host.post({ type: 'action', call, id, entry });
        },
      };
      this.#actions.set(call, pending);
      if (this.#welcomed) pending.send();
    });
  }

  /** The module is gone for now: its views close, which also takes down any `Frame` page it showed. */
  abandon(reason: string) {
    this.#abandonActions(reason);
    for (const root of this.#roots.values())
      root.failure ??= { kind: 'module' };
    this.#changed();
  }

  /** A fresh worker: what the old one was told is void, so each root is drawn on it again. */
  remount() {
    this.#bridge.reset();
    this.#abandonActions('the plugin was restarted', true);
    this.#welcomed = false;
    this.refused = false;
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
    this.#pressed = Date.now();
    this.host.post({ type: 'fn', id: listener, args: [detail] });
  }

  environment(environment: Environment) {
    this.host.post({ type: 'environment', environment });
  }

  close() {
    this.#stop();
    this.#bridge.close();
    this.#abandonActions('the plugin was closed');
    this.#roots.clear();
    this.#renders.clear();
    this.#changed();
    this.#listeners.clear();
  }

  #abandonActions(reason: string, keepUnsent = false) {
    for (const [call, pending] of this.#actions) {
      if (keepUnsent && !pending.sent) continue;
      pending.reject(new Error(reason));
      this.#actions.delete(call);
    }
  }

  /** `navigate` is a user's press on one of the plugin's drawn elements, never the module's own idea. */
  #pressing(): boolean {
    return (
      Date.now() - this.#pressed < GESTURE_MS &&
      [...this.#roots.values()].some((root) => !root.failure)
    );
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
          for (const pending of this.#actions.values()) {
            if (!pending.sent) pending.send();
          }
        }
        if (!verdict || verdict.ok) return;
        log.warn(
          { plugin: this.plugin, reason: verdict.reason },
          'hello refused',
        );
        this.refused = true;
        this.#abandonActions(UNSUPPORTED);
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
