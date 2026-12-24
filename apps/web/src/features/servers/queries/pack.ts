import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import type { Folder, Project } from '@/api/content';
import {
  type Server,
  type ServerRef,
  serverBackupApi,
  serverPackApi,
} from '@/api/server';
import { useInstalled, versionsQuery } from '@/features/content';
import { useRemote } from '@/features/daemon';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { serverStore } from '../model/content-host';
import {
  addedByHand,
  filePack,
  newestVersion,
  type PackChoice,
  projectPack,
} from '../model/pack';
import { useServerFolders } from './content';
import { packQuery, packUpdateQuery } from './options';

const NO_FOLDERS: Folder[] = [];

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

export function useAddedContent(server: Server) {
  const folders = useServerFolders(server);
  const installed = useInstalled(serverStore(server), folders ?? NO_FOLDERS);
  const pack = useServerPack(server);
  return folders && installed.data && pack.isSuccess
    ? addedByHand(installed.data, pack.data)
    : [];
}

export function useInstallPack(server: ServerRef) {
  return useMutation({
    meta: { inlineError: true },
    mutationFn: async ({
      pack: { source },
      clean,
      backup,
    }: {
      pack: PackChoice;
      clean: boolean;
      backup: boolean;
    }) => {
      if (backup) await serverBackupApi.create(server);
      if (source.kind === 'file') {
        await serverPackApi.import(server, source.path, clean);
      } else {
        await serverPackApi.install(server, source.request, clean);
      }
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

export function useChoosePack(catalog: string | null) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (source: Project | string) => {
      if (typeof source === 'string') {
        return filePack(source, await serverPackApi.inspect(source));
      }
      const versions = await queryClient.fetchQuery(
        versionsQuery(catalog, source, {}),
      );
      const version = newestVersion(versions);
      return version
        ? projectPack(source, {
            versionId: version.id,
            version: version.number,
            loaders: version.loaders,
            gameVersions: version.gameVersions,
            serverPackSize: version.serverPack?.size ?? null,
          })
        : null;
    },
    onSuccess: (pack) => {
      if (pack) return;
      notify({ level: 'error', title: m['app.content.no_versions']() });
    },
  });
}
