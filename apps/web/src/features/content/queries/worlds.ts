import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { contentApi } from '@/api/content';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { worldsQuery } from './options';

export function useWorlds(instanceId: string, enabled = true) {
  return useQuery({ ...worldsQuery(instanceId), enabled });
}

export function useWorldCount(instanceId: string) {
  return useWorlds(instanceId).data?.length;
}

export function useRemoveWorld(instanceId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (world: string) => contentApi.removeWorld(instanceId, world),
    onSuccess: (_, world) =>
      notify({
        level: 'success',
        title: m['app.content.notice.world_removed']({ name: world }),
      }),
    onSettled: () => queryClient.invalidateQueries(worldsQuery(instanceId)),
  });
}

export function useBackupWorld(instanceId: string) {
  return useMutation({
    mutationFn: (world: string) => contentApi.backupWorld(instanceId, world),
    onSuccess: (backup) =>
      notify({
        level: 'success',
        title: m['app.content.worlds.backed_up']({ name: backup }),
      }),
  });
}
