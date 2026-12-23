import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { daemonApi } from '@/api/daemon';

import { autostartQuery, binaryQuery, statusQuery } from './options';

export function useDaemonBinary() {
  return useQuery(binaryQuery);
}

export function useSetDaemonBinary() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: daemonApi.setBinary,
    onSuccess: (binary) =>
      queryClient.setQueryData(binaryQuery.queryKey, binary),
    onSettled: () => {
      queryClient.invalidateQueries(binaryQuery);
      queryClient.invalidateQueries(statusQuery);
      queryClient.invalidateQueries(autostartQuery);
    },
  });
}
