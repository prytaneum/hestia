import type { FromWorker } from '@hestia/ui/host';
import type { PluginUiEvent, PluginUiReply } from '@/api';
import { logger } from '@/lib/log';
import type { PluginDaemon } from './daemon';
import type { FrameHost, Unsubscribe } from './frame-host';

const log = logger('plugin-ui');

interface Watch {
  interface: string;
  id: string | null;
}

const failed = { tag: 'failed' } as const;

/**
 * Answers a frame's module for the daemon. The plugin is the frame's own and a request's entry is
 * the one of the view the host drew, whatever a message names.
 */
export class Bridge {
  readonly #watches = new Map<number, Watch>();
  #stops: Unsubscribe[] = [];

  constructor(
    private readonly host: FrameHost,
    private readonly plugin: string,
    private readonly daemon: PluginDaemon,
    private readonly entryOf: (root: string) => string | null,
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
      case 'request':
        this.#settle(
          message.call,
          this.daemon.request(
            this.plugin,
            message.root === null ? null : this.entryOf(message.root),
            message.name,
            JSON.stringify(message.args ?? {}),
          ),
          (value) => JSON.parse(String(value)),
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

  close() {
    for (const stop of this.#stops) stop();
    this.#stops = [];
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
    answer
      .then((reply) => {
        if (reply.error) throw reply.error;
        return read(reply.value);
      })
      .then(
        (value) => this.host.post({ type: 'reply', call, ok: true, value }),
        (failure) =>
          this.host.post({
            type: 'reply',
            call,
            ok: false,
            error: isFault(failure) ? failure : failed,
          }),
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

const isFault = (value: unknown): value is { tag: string; val?: string } =>
  typeof value === 'object' &&
  value !== null &&
  typeof (value as { tag?: unknown }).tag === 'string';
