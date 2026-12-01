import { type FromWorker, hostHello, type ToWorker } from '@hestia/ui/host';
import type { FrameHost } from '@/features/plugins/frame-host';

export interface FakeFrame extends FrameHost {
  readonly started: { plugin: string; digest: string }[];
  readonly posted: ToWorker[];
  terminated: boolean;
  send(message: FromWorker | unknown): void;
  loop(): void;
  silence(): void;
}

export function fakeFrame(): FakeFrame {
  const messages = new Set<(message: unknown) => void>();
  const silences = new Set<() => void>();
  let answering = false;
  let greeted = false;

  const frame: FakeFrame = {
    started: [],
    posted: [],
    terminated: false,
    start(plugin, digest) {
      frame.started.push({ plugin, digest });
      frame.terminated = false;
      answering = true;
      greeted = false;
    },
    post(message) {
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
    },
    onMessage(listener) {
      messages.add(listener);
      return () => void messages.delete(listener);
    },
    onSilence(listener) {
      silences.add(listener);
      return () => void silences.delete(listener);
    },
    send(message) {
      for (const listener of messages) listener(message);
    },
    loop() {
      answering = false;
    },
    silence() {
      for (const listener of silences) listener();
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
