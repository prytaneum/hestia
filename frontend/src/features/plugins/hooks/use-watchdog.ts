import { useMutation, useQuery } from '@tanstack/react-query';
import { useEffect, useRef, useSyncExternalStore } from 'react';
import { pluginMutations, pluginQueries } from '@/queries/plugin';
import type { Phase, Watchdog } from '../watchdog';

export function usePluginPause(plugin: string) {
  const { data } = useQuery(pluginQueries.ui(plugin));
  const set = useMutation(pluginMutations.setUi(plugin));
  return {
    loaded: data !== undefined,
    paused: data?.paused === true,
    pause: () => set.mutateAsync({ paused: true }),
    resume: () => set.mutate({ paused: false }),
  };
}

export function useWatchdog(
  watchdog: Watchdog,
  onFresh?: () => void,
): { phase: Phase; restart: () => void; resume: () => void } {
  const ui = usePluginPause(watchdog.plugin);
  const latest = useRef({ pause: ui.pause, onFresh });
  latest.current = { pause: ui.pause, onFresh };
  const phase = useSyncExternalStore(watchdog.subscribe, () => watchdog.phase);
  const mayRun = ui.loaded && !ui.paused;
  useEffect(() => {
    if (!mayRun) return;
    watchdog.start({
      onPause: () => latest.current.pause(),
      onFresh: () => latest.current.onFresh?.(),
    });
    return () => watchdog.stop();
  }, [watchdog, mayRun]);
  return {
    phase: ui.paused ? 'paused' : phase,
    restart: () => watchdog.restart(),
    resume: ui.resume,
  };
}
