import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { type Server, serverWorldApi } from '@/api/server';
import { useImportFiles } from '@/features/content';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { serverStore } from '../model/content-host';
import { propertiesQuery, worldsQuery } from './options';

export function useServerWorlds(server: Server, enabled: boolean) {
  return useQuery({ ...worldsQuery(server), enabled });
}

export function useAddWorlds(server: Server) {
  const queryClient = useQueryClient();
  const add = useImportFiles(serverStore(server));
  return {
    isPending: add.isPending,
    add: (paths: string[]) =>
      add.mutate(paths, {
        onSettled: () => queryClient.invalidateQueries(worldsQuery(server)),
      }),
  };
}

export function useSwitchWorld(server: Server) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (world: string) => serverWorldApi.use(server, world),
    onSuccess: () => {
      queryClient.invalidateQueries(propertiesQuery(server));
      return queryClient.invalidateQueries(worldsQuery(server));
    },
  });
}

export function useDownloadWorld(server: Server) {
  return useMutation({
    mutationFn: ({ world, target }: { world: string; target: string }) =>
      serverWorldApi.download(server, world, target),
    onSuccess: (_, { world }) =>
      notify({
        level: 'success',
        title: m['app.servers.files.downloaded']({ name: world }),
      }),
  });
}

export function useRemoveServerWorld(server: Server) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (world: string) => serverWorldApi.remove(server, world),
    onSettled: () => queryClient.invalidateQueries(worldsQuery(server)),
  });
}
