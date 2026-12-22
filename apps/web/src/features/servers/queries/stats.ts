import {
  type QueryClient,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';
import { useEffect } from 'react';

import type { Usage } from '@/api/core/usage';
import type { Remote } from '@/api/daemon';
import {
  type MachineStats,
  type ServerRef,
  type ServerUsage,
  type Stats,
  serverStreamApi,
} from '@/api/server';
import { toAppError } from '@/lib/errors';
import { logger } from '@/lib/logger';

import { withSample } from '../model/usage';
import { statsQuery, usageQuery } from './options';

const log = logger.child({ scope: 'server-stats' });

function record(queryClient: QueryClient, remote: string, stats: Stats) {
  queryClient.setQueryData(statsQuery(remote).queryKey, stats);
  const time = Date.parse(stats.time);
  for (const { id, usage } of stats.servers) {
    if (!usage) continue;
    const { cpu, memory } = usage;
    queryClient.setQueryData<Usage[]>(
      usageQuery({ remote, id }).queryKey,
      (prev = []) => withSample(prev, { time, cpu, memory }),
    );
  }
}

function watch(queryClient: QueryClient, remote: string): () => void {
  let active = true;
  const opened = serverStreamApi.watchStats(remote, (stats) => {
    if (active) record(queryClient, remote, stats);
  });
  opened.catch((error) =>
    log.warn({ remote, code: toAppError(error).code }, 'stats unavailable'),
  );
  return () => {
    active = false;
    opened.then(serverStreamApi.close).catch(() => undefined);
  };
}

export function useStatsStream(remotes: readonly Remote[]) {
  const queryClient = useQueryClient();
  const connected = remotes
    .filter((remote) => remote.state === 'connected')
    .map((remote) => remote.name)
    .join(' ');

  useEffect(() => {
    if (!connected) return;
    const stops = connected
      .split(' ')
      .map((remote) => watch(queryClient, remote));
    return () => {
      for (const stop of stops) stop();
    };
  }, [queryClient, connected]);
}

export function useMachineStats(remote: string): MachineStats | undefined {
  return (
    useQuery({
      ...statsQuery(remote),
      select: (stats) => stats?.machine ?? null,
    }).data ?? undefined
  );
}

export function useLiveUsage({
  remote,
  id,
}: ServerRef): ServerUsage | undefined {
  return (
    useQuery({
      ...statsQuery(remote),
      select: (stats) =>
        stats?.servers.find((server) => server.id === id)?.usage ?? null,
    }).data ?? undefined
  );
}

export function useUsageHistory(server: ServerRef): Usage[] {
  return useQuery(usageQuery(server)).data ?? [];
}
