import { useQueries, useQuery } from '@tanstack/react-query';
import { useRouter } from '@tanstack/react-router';
import {
  createContext,
  type ReactNode,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import type { PluginInfo } from '@/api';
import * as api from '@/api';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';
import { getLocale } from '@/paraglide/runtime.js';
import { queryClient } from '@/queries/client';
import { keys } from '@/queries/keys';
import { pluginQueries, usePlugins } from '@/queries/plugin';
import { liveDaemon } from './daemon';
import type { Frame } from './frame';
import { Frames } from './frames';
import { useWatchdog } from './hooks';
import { launchFrame } from './launch';
import { mayNavigate } from './lib';
import { Receiver } from './receiver';
import { forgetKills } from './watchdog';

export interface Pool {
  readonly frames: Frames;
  receiverOf(frame: Frame, plugin: string): Receiver | undefined;
  remount(plugin: string): void;
}

const PoolContext = createContext<Pool | null>(null);

export function usePool(): Pool {
  const pool = useContext(PoolContext);
  if (!pool) throw new Error('usePool needs a PluginFrames above it');
  return pool;
}

function Running({ frame, onFresh }: { frame: Frame; onFresh: () => void }) {
  useWatchdog(frame.watchdog, onFresh);
  return null;
}

function Runner({
  frames,
  plugin,
  onFresh,
}: {
  frames: Frames;
  plugin: string;
  onFresh: () => void;
}) {
  const frame = useSyncExternalStore(frames.subscribe, () =>
    frames.get(plugin),
  );
  return frame && <Running frame={frame} onFresh={onFresh} />;
}

function Runners({ pool }: { pool: Pool }) {
  const plugins = useSyncExternalStore(pool.frames.subscribe, () =>
    pool.frames.plugins().join('\n'),
  );
  if (plugins === '') return null;
  return plugins
    .split('\n')
    .map((plugin) => (
      <Runner
        key={plugin}
        frames={pool.frames}
        plugin={plugin}
        onFresh={() => pool.remount(plugin)}
      />
    ));
}

function useLifecycle(frames: Frames, list: PluginInfo[] | undefined) {
  const seen = useRef(new Map<string, string>());
  useEffect(() => {
    if (!list) return;
    const now = new Map(list.map((info) => [info.id, JSON.stringify(info)]));
    for (const plugin of frames.plugins()) {
      const info = list.find((candidate) => candidate.id === plugin);
      if (info?.state !== 'enabled') {
        forgetKills(plugin);
        frames.close(plugin);
      } else if (seen.current.get(plugin) !== now.get(plugin)) {
        frames.release(plugin);
        const frame = frames.get(plugin);
        if (!frame) continue;
        api.plugin.uiBundle(plugin, getLocale()).then(
          ({ digest }) => {
            const bound = frame.watchdog.digest;
            if (frames.get(plugin) !== frame || bound === digest) return;
            frames.replace(plugin);
            notify.info(
              m['plugin.ui.updated']({ plugin: info.name || plugin }),
            );
          },
          () => undefined,
        );
      }
    }
    seen.current = now;
  }, [frames, list]);
}

function useKeptLive(frames: Frames, list: PluginInfo[] | undefined) {
  const withWidgets = useMemo(
    () =>
      list?.filter(
        (info) => info.state === 'enabled' && info.contributes.widgets.length,
      ),
    [list],
  );
  const states = useQueries({
    queries: (withWidgets ?? []).map((info) => pluginQueries.ui(info.id)),
  });
  const kept =
    withWidgets === undefined || states.some((state) => state.isPending)
      ? undefined
      : withWidgets
          .filter((info, at) =>
            info.contributes.widgets.some((widget) =>
              states[at].data?.keepLive.includes(widget.id),
            ),
          )
          .map((info) => info.id)
          .join('\n');
  const launched = useRef(false);
  useEffect(() => {
    if (kept === undefined) return;
    const plugins = kept === '' ? [] : kept.split('\n');
    if (launched.current) {
      frames.keepLive(plugins);
    } else {
      launched.current = true;
      frames.launch(plugins);
    }
  }, [frames, kept]);
}

export function PluginFrames({
  frames: given,
  children,
}: {
  frames?: Frames;
  children: ReactNode;
}) {
  const [frames] = useState(() => given ?? new Frames(launchFrame));
  const router = useRouter();
  const { data: hello } = useQuery(pluginQueries.hello());
  const { list } = usePlugins();
  const receivers = useRef(
    new Map<string, { frame: Frame; receiver: Receiver }>(),
  );

  useLifecycle(frames, list);
  useKeptLive(frames, list);
  useEffect(
    () =>
      frames.onClose((plugin) => {
        receivers.current.get(plugin)?.receiver.close();
        receivers.current.delete(plugin);
      }),
    [frames],
  );

  const pool = useMemo<Pool>(
    () => ({
      frames,
      receiverOf(frame, plugin) {
        if (!hello) return undefined;
        const held = receivers.current.get(plugin);
        if (held?.frame === frame) return held.receiver;
        held?.receiver.close();
        const receiver = new Receiver(
          frame.host,
          plugin,
          hello,
          liveDaemon,
          (path) => {
            const scope = queryClient
              .getQueryData<PluginInfo[]>(keys.plugins.list())
              ?.find((info) => info.id === plugin)?.entries;
            if (!mayNavigate(plugin, path, scope)) return false;
            router.history.push(path);
            return true;
          },
        );
        receivers.current.set(plugin, { frame, receiver });
        return receiver;
      },
      remount: (plugin) => receivers.current.get(plugin)?.receiver.remount(),
    }),
    [frames, hello, router],
  );

  return (
    <PoolContext value={pool}>
      {children}
      <Runners pool={pool} />
    </PoolContext>
  );
}
