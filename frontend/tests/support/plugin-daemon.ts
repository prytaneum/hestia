import type { PluginUiEvent, PluginUiReply } from '@/api';
import type { PluginDaemon } from '@/features/plugins/frame/daemon';

export interface FakePluginDaemon extends PluginDaemon {
  readonly calls: unknown[][];
  readonly requests: unknown[][];
  readonly runs: unknown[][];
  readonly fetches: unknown[][];
  readonly consoles: unknown[][];
  readonly subscribed: string[];
  readonly unsubscribed: string[];
  answer: (() => Promise<PluginUiReply>) | undefined;
  push(event: Partial<PluginUiEvent>): void;
  reconnect(): void;
}

export function fakePluginDaemon(): FakePluginDaemon {
  const events = new Set<(event: PluginUiEvent) => void>();
  const reconnects = new Set<() => void>();
  let opened = 0;
  const daemon: FakePluginDaemon = {
    calls: [],
    requests: [],
    runs: [],
    fetches: [],
    consoles: [],
    subscribed: [],
    unsubscribed: [],
    answer: undefined,
    async call(...args) {
      daemon.calls.push(args);
      return daemon.answer?.() ?? { value: ['listed'] };
    },
    async subscribe(plugin, interfaceName) {
      daemon.subscribed.push(`${plugin}:${interfaceName}`);
      return { value: `sub-${++opened}` };
    },
    async unsubscribe(id) {
      daemon.unsubscribed.push(id);
    },
    async request(...args) {
      daemon.requests.push(args);
      return { value: '{"answer":1}' };
    },
    async run(...args) {
      daemon.runs.push(args);
    },
    async fetch(...args) {
      daemon.fetches.push(args);
      return { value: { status: 200, headers: [], body: '' } };
    },
    async console(...args) {
      daemon.consoles.push(args);
    },
    onEvent(handler) {
      events.add(handler);
      return () => void events.delete(handler);
    },
    onReconnect(handler) {
      reconnects.add(handler);
      return () => void reconnects.delete(handler);
    },
    push(event) {
      for (const handler of events) {
        handler({
          subscription: '',
          plugin: 'Watcher',
          interface: '',
          event: null,
          ...event,
        });
      }
    },
    reconnect() {
      for (const handler of reconnects) handler();
    },
  };
  return daemon;
}
