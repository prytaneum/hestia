import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { catalogApi, type Project } from '@/api/content';
import { type ServerRef, serverPackApi } from '@/api/server';
import { useRemote } from '@/features/daemon';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { filePack, projectPack } from '../model/pack';
import { packQuery, packUpdateQuery } from './options';

export function useServerPack(server: ServerRef) {
  const link = useRemote(server.remote);
  return useQuery({
    ...packQuery(server),
    enabled: link?.state === 'connected',
  });
}

export function useServerPackUpdate(server: ServerRef, enabled: boolean) {
  return useQuery({ ...packUpdateQuery(server), enabled });
}

export function useApplyServerPack(server: ServerRef) {
  const pack = useServerPack(server).data;
  return useMutation({
    meta: { inlineError: true },
    mutationFn: async (versionId: string) => {
      if (!pack?.link) return;
      const { provider, projectId } = pack.link;
      await serverPackApi.install(server, { provider, projectId, versionId });
    },
  });
}

export function useUnlinkServerPack(server: ServerRef) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: () => serverPackApi.unlink(server),
    onSuccess: () => {
      queryClient.setQueryData(packQuery(server).queryKey, null);
      queryClient.removeQueries(packUpdateQuery(server));
    },
  });
}

export function useChoosePack() {
  return useMutation({
    mutationFn: async (source: Project | string) => {
      if (typeof source === 'string') {
        return filePack(source, await serverPackApi.inspect(source));
      }
      const versions = await catalogApi.versions(
        source.provider,
        source.id,
        'modpack',
        {},
      );
      return projectPack(source, versions);
    },
    onSuccess: (pack) => {
      if (pack) return;
      notify({ level: 'error', title: m['app.content.no_versions']() });
    },
  });
}
