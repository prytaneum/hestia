import { type FromWorker, hostHello, type ToWorker } from '@hestia/ui/host';
import type { FrameHost } from '@/features/plugins/frame/frame-host';

export interface FakeFrame extends FrameHost {
  readonly started: { plugin: string; digest: string }[];
  readonly posted: ToWorker[];
  readonly dropped: ToWorker[];
  terminated: boolean;
  digest: string;
  send(message: FromWorker | unknown): void;
  loop(): void;
}

/**
 * `strict` is the real host's rule: a message posted while no worker runs is queued, and starting
 * a worker empties the queue, so only what is posted after `start` reaches it.
 */
export function fakeFrame({ strict = false } = {}): FakeFrame {
  const messages = new Set<(message: unknown) => void>();
  let answering = false;
  let greeted = false;
  let running = !strict;

  const frame: FakeFrame = {
    started: [],
    posted: [],
    dropped: [],
    terminated: false,
    digest: '',
    start(plugin, digest) {
      frame.digest = digest;
      frame.started.push({ plugin, digest });
      frame.terminated = false;
      answering = true;
      greeted = false;
      running = true;
    },
    post(message) {
      if (!running) {
        frame.dropped.push(message);
        return;
      }
      frame.posted.push(message);
      if (message.type !== 'ping') return;
      queueMicrotask(() => {
        if (!answering || frame.terminated) return;
        if (!greeted) {
          greeted = true;
          frame.send({ type: 'hello', hello: hostHello() });
        }
        frame.send({ type: 'pong' });
      });
    },
    terminate() {
      frame.terminated = true;
      running = !strict;
    },
    onMessage(listener) {
      messages.add(listener);
      return () => void messages.delete(listener);
    },
    send(message) {
      for (const listener of messages) listener(message);
    },
    loop() {
      answering = false;
    },
  };
  return frame;
}

export { ROOT_ID as ROOT } from '@remote-dom/core';

type Properties = Record<string, unknown>;

export const element = (
  id: string,
  name: string,
  properties: Properties = {},
  children: unknown[] = [],
  eventListeners: Record<string, number> = {},
) => ({
  id,
  type: 1,
  element: name,
  properties,
  eventListeners,
  children,
});

export const text = (id: string, data: string) => ({ id, type: 3, data });

export const insert = (parent: string, node: unknown, index = 0) =>
  [0, parent, node, index] as const;

export const remove = (parent: string, index: number) =>
  [1, parent, index] as const;

export const retext = (id: string, data: string) => [2, id, data] as const;

export const set = (id: string, name: string, value: unknown) =>
  [3, id, name, value, 1] as const;

export const listen = (id: string, event: string, listener: number | null) =>
  [3, id, event, listener, 3] as const;

export const mutate = (root: string, ...records: unknown[]) => ({
  type: 'mutate',
  root,
  records,
});
