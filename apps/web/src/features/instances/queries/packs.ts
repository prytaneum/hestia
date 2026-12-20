import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import type { InstallRequest } from '@/api/content';
import {
  type Instance,
  type InstanceStatus,
  instanceApi,
} from '@/api/instance';
import { setEntry } from '@/lib/keyed-query';

import {
  detailQuery,
  listQuery,
  packQuery,
  packUpdateQuery,
  statusesQuery,
} from './options';

export function usePack(id: string) {
  return useQuery(packQuery(id));
}

export function usePackUpdate(id: string, enabled: boolean) {
  return useQuery({ ...packUpdateQuery(id), enabled });
}

function useCreateFromPack<T>(start: (input: T) => Promise<Instance>) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: start,
    onSuccess: (instance) => {
      queryClient.setQueryData(detailQuery(instance.id).queryKey, instance);
      setEntry<InstanceStatus>(
        queryClient,
        statusesQuery.queryKey,
        instance.id,
        { state: 'resolving' },
      );
      queryClient.invalidateQueries(listQuery);
    },
  });
}

export function useInstallPack() {
  return useCreateFromPack((request: InstallRequest) =>
    instanceApi.installPack(request),
  );
}

export function useImportPack() {
  return useCreateFromPack(instanceApi.importPack);
}

export function useUpdatePack(id: string) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (versionId: string) => instanceApi.updatePack(id, versionId),
    onMutate: () =>
      setEntry<InstanceStatus>(queryClient, statusesQuery.queryKey, id, {
        state: 'resolving',
      }),
    onError: () => queryClient.invalidateQueries(statusesQuery),
  });
}
