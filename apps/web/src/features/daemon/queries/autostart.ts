import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { daemonApi } from '@/api/daemon';

import { autostartQuery } from './options';

export function useDaemonAutostart() {
  return useQuery(autostartQuery);
}

export function useSetDaemonAutostart() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: daemonApi.setAutostart,
    onSettled: () => queryClient.invalidateQueries(autostartQuery),
  });
}
