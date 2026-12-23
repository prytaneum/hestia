import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { daemonApi } from '@/api/daemon';

import { statusQuery } from './options';

export function useDaemonStatus() {
  return useQuery(statusQuery);
}

export function useStartDaemon() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: daemonApi.start,
    onSettled: () => queryClient.invalidateQueries(statusQuery),
  });
}

export function useRestartDaemon() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: daemonApi.restart,
    onSettled: () => queryClient.invalidateQueries(statusQuery),
  });
}
