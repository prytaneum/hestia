import { useMutation, useQuery } from '@tanstack/react-query';
import { useEffect, useRef, useSyncExternalStore } from 'react';
import { pluginMutations, pluginQueries } from '@/queries/plugin';
import type { Phase, Watchdog } from '../frame/watchdog';

export function usePluginPause(plugin: string) {
  const { data } = useQuery(pluginQueries.ui(plugin));
  const set = useMutation(pluginMutations.setUi(plugin));
  const keepLive = data?.keepLive ?? [];
  return {
    loaded: data !== undefined,
    paused: data?.paused === true,
    keepLive,
    pause: () => set.mutateAsync({ paused: true }),
    resume: () => set.mutate({ paused: false }),
    keep: (widget: string, on: boolean) =>
      set.mutate({
        keepLive: on
          ? [...new Set([...keepLive, widget])]
          : keepLive.filter((id) => id !== widget),
      }),
  };
}

export interface WorkerState {
  phase: Phase;
  restart: () => void;
  resume: () => void;
}

/** What a mounted root shows of a worker that another component keeps running. */
export function useWorkerState(watchdog: Watchdog): WorkerState {
  const ui = usePluginPause(watchdog.plugin);
  const phase = useSyncExternalStore(watchdog.subscribe, () => watchdog.phase);
  return {
    phase: ui.paused ? 'paused' : phase,
    restart: () => watchdog.restart(),
    resume: ui.resume,
  };
}

export function useWatchdog(
  watchdog: Watchdog,
  onFresh?: () => void,
): WorkerState {
  const ui = usePluginPause(watchdog.plugin);
  const latest = useRef({ pause: ui.pause, onFresh });
  latest.current = { pause: ui.pause, onFresh };
  const state = useWorkerState(watchdog);
  const mayRun = ui.loaded && !ui.paused;
  useEffect(() => {
    if (!mayRun) return;
    watchdog.start({
      onPause: () => latest.current.pause(),
      onFresh: () => latest.current.onFresh?.(),
    });
    return () => watchdog.stop();
  }, [watchdog, mayRun]);
  return state;
}
