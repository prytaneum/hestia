import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { type ServerRef, serverApi } from '@/api/server';

import { propertiesQuery } from './options';

export function useServerProperties(server: ServerRef) {
  return useQuery(propertiesQuery(server));
}

export function useRefreshProperties(server: ServerRef) {
  const queryClient = useQueryClient();
  return () => void queryClient.invalidateQueries(propertiesQuery(server));
}

export function useSetProperties(server: ServerRef) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (changes: Record<string, string>) =>
      serverApi.setProperties(server, changes),
    onSuccess: (properties) =>
      queryClient.setQueryData(propertiesQuery(server).queryKey, properties),
  });
}
