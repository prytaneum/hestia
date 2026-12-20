import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { contentApi } from '@/api/content';

import { worldsQuery } from './options';

export function useWorlds(instanceId: string, enabled = true) {
  return useQuery({ ...worldsQuery(instanceId), enabled });
}

export function useRemoveWorld(instanceId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (world: string) => contentApi.removeWorld(instanceId, world),
    onSettled: () => queryClient.invalidateQueries(worldsQuery(instanceId)),
  });
}

export function useBackupWorld(instanceId: string) {
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (world: string) => contentApi.backupWorld(instanceId, world),
  });
}
