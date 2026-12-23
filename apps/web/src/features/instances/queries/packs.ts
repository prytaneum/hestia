import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import type { InstallRequest } from '@/api/content';
import {
  type Instance,
  type InstanceStatus,
  instanceApi,
  packApi,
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

export function useCreateAndStart<T>(start: (input: T) => Promise<Instance>) {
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
  return useCreateAndStart((request: InstallRequest) =>
    packApi.install(request),
  );
}

export function useImportPack() {
  return useCreateAndStart(packApi.import);
}

export function useDuplicateInstance() {
  return useCreateAndStart(({ id, name }: Pick<Instance, 'id' | 'name'>) =>
    instanceApi.duplicate(id, name),
  );
}

export function useUpdatePack(id: string) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (versionId: string) => packApi.update(id, versionId),
    onMutate: () =>
      setEntry<InstanceStatus>(queryClient, statusesQuery.queryKey, id, {
        state: 'resolving',
      }),
    onError: () => queryClient.invalidateQueries(statusesQuery),
  });
}

export function useUnlinkPack(id: string) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: () => packApi.unlink(id),
    onSuccess: () => {
      queryClient.setQueryData(packQuery(id).queryKey, null);
      queryClient.removeQueries(packUpdateQuery(id));
    },
  });
}
