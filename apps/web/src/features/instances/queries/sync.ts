import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { type SharedOption, type SyncKind, syncApi } from '@/api/instance';

import {
  instanceSyncQuery,
  sharedOptionsQuery,
  syncKey,
  syncSourcesQuery,
  syncStatusQuery,
} from './options';

export function useSyncStatus() {
  return useQuery(syncStatusQuery);
}

export function useSyncSources(kind: SyncKind) {
  return useQuery(syncSourcesQuery(kind));
}

export function useInstanceSync(id: string) {
  return useQuery(instanceSyncQuery(id));
}

export function useSharedOptions() {
  return useQuery(sharedOptionsQuery);
}

export function useEnableSync() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: ({ kind, source }: { kind: SyncKind; source: string | null }) =>
      syncApi.enable(kind, source),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: syncKey }),
  });
}

export function useDisableSync() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: syncApi.disable,
    onSettled: () => queryClient.invalidateQueries({ queryKey: syncKey }),
  });
}

export function useSetInstanceSync(id: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ kind, included }: { kind: SyncKind; included: boolean }) =>
      syncApi.setInstance(id, kind, included),
    onSettled: () => queryClient.invalidateQueries(instanceSyncQuery(id)),
  });
}

export function useEditSharedOption() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({ key, value, synced }: EditedOption) => {
      if (value !== undefined) await syncApi.setOption(key, value);
      if (synced !== undefined) await syncApi.setOptionSynced(key, synced);
    },
    onMutate: ({ key, ...edit }) => {
      queryClient.setQueryData(sharedOptionsQuery.queryKey, (options) =>
        options?.map((option) =>
          option.key === key ? { ...option, ...edit } : option,
        ),
      );
    },
    onError: () => queryClient.invalidateQueries(sharedOptionsQuery),
  });
}

type EditedOption = Pick<SharedOption, 'key'> &
  Partial<Pick<SharedOption, 'value' | 'synced'>>;
