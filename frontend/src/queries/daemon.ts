import { queryOptions, useMutation, useQuery } from '@tanstack/react-query';
import { useEffect, useReducer } from 'react';
import { uptime as formatUptime } from '@/lib/format';
import type { DaemonStatusResult } from '../api';
import * as api from '../api/daemon';
import { useConnection } from './core/connection';
import { keys } from './core/keys';
import { mutation, optimisticUpdate } from './core/mutation';

const daemonQueries = {
  status: () =>
    queryOptions({
      queryKey: keys.daemon.status(),
      queryFn: () => api.status(),
    }),
};

const daemonMutations = {
  start: () =>
    mutation<DaemonStatusResult, void>({
      mutationKey: [...keys.daemon.all, 'start'],
      mutationFn: () => api.start(),
      invalidates: () => [keys.daemon.all],
    }),
  restart: () =>
    mutation<DaemonStatusResult, void>({
      mutationKey: [...keys.daemon.all, 'restart'],
      mutationFn: () => api.restart(),
      optimistic: () =>
        optimisticUpdate<DaemonStatusResult>(
          keys.daemon.status(),
          (status) => ({
            ...status,
            uptimeSeconds: 0,
          }),
        ),
      invalidates: () => [keys.daemon.all],
    }),
};

function useLiveUptime(
  status: DaemonStatusResult | undefined,
  updatedAt: number,
): string | null {
  const [, tick] = useReducer((n: number) => n + 1, 0);
  useEffect(() => {
    const id = setInterval(tick, 1000);
    return () => clearInterval(id);
  }, []);
  if (!status) return null;
  const anchorMs = updatedAt - status.uptimeSeconds * 1000;
  const seconds = Math.max(0, (Date.now() - anchorMs) / 1000);
  return formatUptime(seconds);
}

export function useDaemon() {
  const connected = useConnection() === 'connected';
  const status = useQuery({ ...daemonQueries.status(), enabled: connected });
  const uptime = useLiveUptime(status.data, status.dataUpdatedAt);
  const start = useMutation(daemonMutations.start());
  const restart = useMutation(daemonMutations.restart());
  return {
    connected,
    status: status.data,
    uptime,
    start,
    restart,
    busy: start.isPending || restart.isPending,
  };
}
