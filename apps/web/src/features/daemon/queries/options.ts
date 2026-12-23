import { queryOptions } from '@tanstack/react-query';

import { daemonApi } from '@/api/daemon';

const daemonKey = ['daemon'] as const;

export const statusQuery = queryOptions({
  queryKey: [...daemonKey, 'status'],
  queryFn: daemonApi.status,
  staleTime: 0,
  refetchOnWindowFocus: true,
});

export const binaryQuery = queryOptions({
  queryKey: [...daemonKey, 'binary'],
  queryFn: daemonApi.binary,
  staleTime: 0,
  refetchOnWindowFocus: true,
});

export const autostartQuery = queryOptions({
  queryKey: [...daemonKey, 'autostart'],
  queryFn: daemonApi.autostart,
});

export const remotesQuery = queryOptions({
  queryKey: [...daemonKey, 'remotes'],
  queryFn: daemonApi.remotes,
});
