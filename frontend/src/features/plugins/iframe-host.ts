import type {
  Environment,
  FromFrame,
  ToFrame,
  ToWorker,
} from '@hestia/ui/host';
import { convertFileSrc } from '@tauri-apps/api/core';
import { logger } from '@/lib/log';
import type { FrameHost, Unsubscribe } from './frame-host';

const SCHEME = 'hestia-plugin';
const CRASH_LOG_MAX = 200;
const log = logger('plugin-ui');

export function frameUrl(plugin: string, digest: string): string {
  return `${convertFileSrc('', SCHEME)}${plugin}/${digest}/frame.html`;
}

/**
 * One hidden frame of one plugin, in an opaque origin (`sandbox="allow-scripts"`, never
 * `allow-same-origin`). All traffic is on ports the host transfers: the frame is judged by the
 * port it holds, so the host reads no window message at all. The invoke key and anything that
 * carries it never go to the frame.
 */
export class IframeHost implements FrameHost {
  readonly #messages = new Set<(message: unknown) => void>();
  readonly #silences = new Set<() => void>();
  #plugin = '';
  #frame: HTMLIFrameElement | undefined;
  #control: MessagePort | undefined;
  #bridge: MessagePort | undefined;
  #environment: Environment | undefined;
  #queued: ToWorker[] = [];
  #terminated = false;

  constructor(private readonly parent: HTMLElement = document.body) {}

  /** Whether `terminate` was called since the last `start`. */
  get terminated() {
    return this.#terminated;
  }

  start(plugin: string, digest: string) {
    this.#teardown();
    this.#terminated = false;
    this.#plugin = plugin;
    const frame = document.createElement('iframe');
    frame.hidden = true;
    frame.setAttribute('sandbox', 'allow-scripts');
    frame.addEventListener('load', () => this.#loaded(frame), { once: true });
    frame.src = frameUrl(plugin, digest);
    this.#frame = frame;
    this.parent.append(frame);
  }

  post(message: ToWorker) {
    if (message.type === 'environment') {
      this.#environment = message.environment;
      if (!this.#bridge) {
        this.#launch();
        return;
      }
    }
    if (this.#bridge) this.#bridge.postMessage(message);
    else this.#queued.push(message);
  }

  terminate() {
    this.#terminated = true;
    this.#teardown();
  }

  #teardown() {
    this.#control?.close();
    this.#bridge?.close();
    this.#frame?.remove();
    this.#control = this.#bridge = this.#frame = undefined;
    this.#queued = [];
  }

  onMessage(listener: (message: unknown) => void): Unsubscribe {
    this.#messages.add(listener);
    return () => void this.#messages.delete(listener);
  }

  onSilence(listener: () => void): Unsubscribe {
    this.#silences.add(listener);
    return () => void this.#silences.delete(listener);
  }

  #loaded(frame: HTMLIFrameElement) {
    if (frame !== this.#frame || !frame.contentWindow) return;
    const control = new MessageChannel();
    control.port1.onmessage = ({ data }) => this.#fromFrame(data);
    this.#control = control.port1;
    frame.contentWindow.postMessage({ type: 'init' }, '*', [control.port2]);
    this.#launch();
  }

  #launch() {
    if (!this.#control || !this.#environment || this.#bridge) return;
    const bridge = new MessageChannel();
    bridge.port1.onmessage = ({ data }) => {
      for (const listener of this.#messages) listener(data);
    };
    this.#bridge = bridge.port1;
    const order: ToFrame = { type: 'start', environment: this.#environment };
    this.#control.postMessage(order, [bridge.port2]);
    for (const message of this.#queued) bridge.port1.postMessage(message);
    this.#queued = [];
  }

  #fromFrame(data: unknown) {
    const { type, message } = (data ?? {}) as Partial<FromFrame>;
    if (type !== 'crashed') return;
    log.warn(
      {
        plugin: this.#plugin,
        message: String(message).slice(0, CRASH_LOG_MAX),
      },
      'worker crashed',
    );
    for (const listener of this.#silences) listener();
  }
}
