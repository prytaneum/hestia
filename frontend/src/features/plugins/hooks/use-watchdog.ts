import { useMutation, useQuery } from '@tanstack/react-query';
import { useEffect, useMemo, useRef, useSyncExternalStore } from 'react';
import { pluginMutations, pluginQueries } from '@/queries/plugin';
import type { FrameHost } from '../frame-host';
import { KillHistory, type Phase, Watchdog } from '../watchdog';

const histories = new Map<string, KillHistory>();

function historyOf(plugin: string, digest: string): KillHistory {
  const key = `${plugin}:${digest}`;
  let found = histories.get(key);
  if (!found) {
    found = new KillHistory();
    histories.set(key, found);
  }
  return found;
}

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

/** No worker runs while the plugin's UI is paused in the daemon; resuming starts one. */
export function useWatchdog(
  host: FrameHost,
  plugin: string,
  digest: string,
  onFresh?: () => void,
): { phase: Phase; restart: () => void; resume: () => void } {
  const ui = usePluginPause(plugin);
  const latest = useRef({ pause: ui.pause, onFresh });
  latest.current = { pause: ui.pause, onFresh };
  const watchdog = useMemo(
    () =>
      new Watchdog(host, {
        plugin,
        digest,
        kills: historyOf(plugin, digest),
        onPause: () => latest.current.pause(),
        onFresh: () => latest.current.onFresh?.(),
      }),
    [host, plugin, digest],
  );
  const phase = useSyncExternalStore(watchdog.subscribe, () => watchdog.phase);
  const mayRun = ui.loaded && !ui.paused;
  useEffect(() => {
    if (!mayRun) return;
    watchdog.start();
    return () => watchdog.stop();
  }, [watchdog, mayRun]);
  return {
    phase: ui.paused ? 'paused' : phase,
    restart: () => watchdog.restart(),
    resume: ui.resume,
  };
}
