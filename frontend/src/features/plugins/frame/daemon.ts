import {
  type ConsoleLevel,
  callTimeout,
  clipConsoleText,
  type FetchRequest,
  type Hello,
  hostHello,
} from '@hestia/ui/host';
import type { PluginUiEvent, PluginUiReply } from '@/api';
import * as api from '@/api';
import { configQueries } from '@/queries/config';
import { queryClient } from '@/queries/core/client';
import type { Unsubscribe } from './frame-host';

/** What a frame's bridge asks of the daemon, as the frame's plugin and nobody else. */
export interface PluginDaemon {
  call(
    plugin: string,
    interfaceName: string,
    name: string,
    args: unknown[],
  ): Promise<PluginUiReply>;
  subscribe(plugin: string, interfaceName: string): Promise<PluginUiReply>;
  unsubscribe(id: string): Promise<unknown>;
  request(
    plugin: string,
    entry: string | null,
    name: string,
    args: string,
  ): Promise<PluginUiReply>;
  run(plugin: string, command: string, args: string): Promise<unknown>;
  fetch(plugin: string, request: FetchRequest): Promise<PluginUiReply>;
  /** A line of the module's console; the daemon writes it to the plugin log in developer mode only. */
  console(plugin: string, level: ConsoleLevel, text: string): Promise<unknown>;
  onEvent(handler: (event: PluginUiEvent) => void): Unsubscribe;
  /** Calls `handler` each time the daemon connection comes back after it was lost. */
  onReconnect(handler: () => void): Unsubscribe;
}

const stopping = (stop: Promise<() => void>): Unsubscribe => {
  return () => void stop.then((end) => end());
};

const DEFAULT_WAIT_S = 10;
const MARGIN_S = 5;
const DEVELOPER_FRESH_MS = 5000;

const developerMode = () =>
  queryClient
    .fetchQuery({
      ...configQueries.value('plugins.developer'),
      staleTime: DEVELOPER_FRESH_MS,
    })
    .then(
      (value) => value === true,
      () => false,
    );

export const liveDaemon: PluginDaemon = {
  call: (plugin, interfaceName, name, args) =>
    api.plugin.uiCall(
      plugin,
      interfaceName,
      name,
      args,
      // The daemon enforces the table's wait itself and answers it as `failed`; the margin lets that
      // answer arrive before the desktop gives up.
      ((callTimeout(interfaceName, name) ?? DEFAULT_WAIT_S) + MARGIN_S) * 1000,
    ),
  subscribe: api.plugin.uiSubscribe,
  unsubscribe: api.plugin.uiUnsubscribe,
  request: api.plugin.uiRequest,
  fetch: (plugin, { method, url, headers, body }) =>
    api.plugin.uiFetch({ plugin, method, url, headers, body }),
  run: (plugin, command, args) =>
    api.plugin.run(plugin, command, args, { id: api.jobId('plugin-ui') }),
  console: async (plugin, level, text) =>
    (await developerMode())
      ? api.plugin.uiConsole(plugin, level, clipConsoleText(text))
      : undefined,
  onEvent: (handler) => stopping(api.onTopic('plugin.ui.event', handler)),
  onReconnect(handler) {
    let lost = false;
    return stopping(
      api.onConnectionChange((state) => {
        if (state === 'disconnected') lost = true;
        else if (lost) {
          lost = false;
          handler();
        }
      }),
    );
  },
};

/** The hello a host judges a module's against: the packages this daemon's tables serve. */
export async function servedHello(): Promise<Hello> {
  return hostHello(await api.plugin.uiPackages());
}
