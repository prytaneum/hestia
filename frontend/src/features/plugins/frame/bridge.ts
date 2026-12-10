import type { FromWorker } from '@hestia/ui/host';
import { HestiaError, type PluginUiEvent, type PluginUiReply } from '@/api';
import { logger } from '@/lib/log';
import type { PluginDaemon } from './daemon';
import type { FrameHost, Unsubscribe } from './frame-host';

const log = logger('plugin-ui');

interface Watch {
  interface: string;
  id: string | null;
}

interface Fault {
  tag: string;
  val?: string;
}

const failed: Fault = { tag: 'failed' };
const undrawn: Fault = { tag: 'invalid', val: 'the view is not shown' };
const refused: Fault = { tag: 'denied' };

/**
 * Answers a frame's module for the daemon. The plugin is the frame's own and a request's entry is
 * the one of the view the host drew for the root it names, whatever else a message names.
 */
export class Bridge {
  readonly #watches = new Map<number, Watch>();
  #stops: Unsubscribe[] = [];
  #generation = 0;

  constructor(
    private readonly host: Pick<FrameHost, 'post'>,
    private readonly plugin: string,
    private readonly daemon: PluginDaemon,
    private readonly entryOf: (root: string) => string | null | undefined,
    private readonly navigate: (path: string) => boolean,
  ) {}

  /** `true` when the message was a module's call on the daemon. */
  handle(message: FromWorker): boolean {
    switch (message.type) {
      case 'call':
        this.#settle(
          message.call,
          this.daemon.call(
            this.plugin,
            message.interface,
            message.function,
            message.args,
          ),
        );
        return true;
      case 'request': {
        const entry = message.root === null ? null : this.entryOf(message.root);
        this.#settle(
          message.call,
          entry === undefined
            ? Promise.reject(undrawn)
            : this.daemon.request(
                this.plugin,
                entry,
                message.name,
                JSON.stringify(message.args ?? {}),
              ),
          (value) => JSON.parse(String(value)),
        );
        return true;
      }
      case 'fetch':
        this.#settle(
          message.call,
          this.daemon.fetch(this.plugin, message.request),
        );
        return true;
      case 'run':
        this.#settle(
          message.call,
          this.daemon
            .run(
              this.plugin,
              message.command,
              JSON.stringify(message.args ?? {}),
            )
            .then(() => ({ value: null })),
        );
        return true;
      case 'navigate':
        this.#settle(
          message.call,
          this.navigate(message.path)
            ? Promise.resolve({ value: null })
            : Promise.reject(refused),
        );
        return true;
      case 'console':
        this.daemon
          .console(this.plugin, message.level, message.text)
          .catch((error) =>
            log.debug({ plugin: this.plugin, error: String(error) }, 'console'),
          );
        return true;
      case 'subscribe':
        if (!this.#watches.has(message.sub)) {
          const watch = { interface: message.interface, id: null };
          this.#watches.set(message.sub, watch);
          this.#open(message.sub, watch);
        }
        return true;
      case 'unsubscribe': {
        const watch = this.#watches.get(message.sub);
        this.#watches.delete(message.sub);
        if (watch?.id) this.#end(watch.id);
        return true;
      }
      default:
        return false;
    }
  }

  /** For a worker that was replaced: its calls go unanswered and its subscriptions end. */
  reset() {
    this.#generation++;
    this.#endAll();
  }

  close() {
    for (const stop of this.#stops) stop();
    this.#stops = [];
    this.#endAll();
  }

  #endAll() {
    for (const watch of this.#watches.values()) {
      if (watch.id) this.#end(watch.id);
    }
    this.#watches.clear();
  }

  #settle(
    call: number,
    answer: Promise<PluginUiReply | { value: null; error?: undefined }>,
    read: (value: unknown) => unknown = (value) => value,
  ) {
    const generation = this.#generation;
    const post = (message: Parameters<FrameHost['post']>[0]) => {
      if (generation === this.#generation) this.host.post(message);
    };
    answer
      .then((reply) => {
        if (reply.error) throw reply.error;
        return read(reply.value);
      })
      .then(
        (value) => post({ type: 'reply', call, ok: true, value }),
        (failure) =>
          post({ type: 'reply', call, ok: false, error: faultOf(failure) }),
      );
  }

  #open(sub: number, watch: Watch) {
    if (this.#stops.length === 0) {
      this.#stops = [
        this.daemon.onEvent((event) => this.#heard(event)),
        this.daemon.onReconnect(() => this.#reopen()),
      ];
    }
    this.daemon.subscribe(this.plugin, watch.interface).then(
      (reply) => {
        const id = reply.error ? null : String(reply.value);
        if (this.#watches.get(sub) !== watch) {
          if (id) this.#end(id);
          return;
        }
        if (id === null) {
          log.warn(
            { plugin: this.plugin, interface: watch.interface },
            'a subscription was refused',
          );
          this.#watches.delete(sub);
          return;
        }
        watch.id = id;
      },
      (error) =>
        log.warn(
          { plugin: this.plugin, error: String(error) },
          'cannot subscribe',
        ),
    );
  }

  #end(id: string) {
    this.daemon
      .unsubscribe(id)
      .catch((error) =>
        log.debug({ plugin: this.plugin, error: String(error) }, 'unsubscribe'),
      );
  }

  #heard(event: PluginUiEvent) {
    if (event.plugin !== this.plugin) return;
    for (const [sub, watch] of this.#watches) {
      if (watch.id === event.subscription) {
        this.host.post({ type: 'event', sub, event: event.event });
      }
    }
  }

  #reopen() {
    for (const [sub, watch] of this.#watches) {
      watch.id = null;
      this.#open(sub, watch);
    }
  }
}

const isFault = (value: unknown): value is Fault =>
  typeof value === 'object' &&
  value !== null &&
  typeof (value as { tag?: unknown }).tag === 'string';

function faultOf(failure: unknown): Fault {
  if (isFault(failure)) return failure;
  if (failure instanceof HestiaError) {
    const { info } = failure;
    if (info?.kind === 'unsupported_operation') return { tag: 'unsupported' };
    if (info?.kind === 'plugin_disabled') {
      return { tag: 'denied', val: info.plugin };
    }
    if (info?.kind === 'plugin_busy') return { tag: 'busy' };
  }
  return failed;
}
