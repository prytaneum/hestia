import {
  queryOptions,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import { type PresenceSettings, presenceApi } from '@/api/presence';

const presenceQuery = queryOptions({
  queryKey: ['app', 'presence'],
  queryFn: presenceApi.get,
  staleTime: Number.POSITIVE_INFINITY,
});

export function usePresence() {
  return useQuery(presenceQuery);
}

export function useSetPresence() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (settings: PresenceSettings) => presenceApi.set(settings),
    onSuccess: (_, settings) => {
      queryClient.setQueryData(
        presenceQuery.queryKey,
        (info) => info && { ...info, settings },
      );
    },
  });
}
