import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import {
  multiplayerApi,
  type NewServer,
  type SavedServer,
} from '@/api/multiplayer';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { serversQuery } from './options';

export function useServers(instanceId: string) {
  return useQuery(serversQuery(instanceId));
}

export function useServerCount(instanceId: string) {
  return useServers(instanceId).data?.length;
}

export function useSaveServer(instanceId: string, editing: SavedServer | null) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (server: NewServer) =>
      editing
        ? multiplayerApi.update(instanceId, editing.address, server)
        : multiplayerApi.add(instanceId, server),
    onSettled: () => queryClient.invalidateQueries(serversQuery(instanceId)),
  });
}

export function useRemoveServer(instanceId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (server: SavedServer) =>
      multiplayerApi.remove(instanceId, server.address),
    onSuccess: (_, server) =>
      notify({
        level: 'success',
        title: m['app.multiplayer.notice.removed']({ name: server.name }),
      }),
    onSettled: () => queryClient.invalidateQueries(serversQuery(instanceId)),
  });
}
