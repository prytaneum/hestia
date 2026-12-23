import { useQuery } from '@tanstack/react-query';

import type { Folder } from '@/api/content';
import type { Remote } from '@/api/daemon';
import type { Server } from '@/api/server';
import { useInstalled } from '@/features/content';
import { useRemote } from '@/features/daemon';

import { lacksKey, missingKey, serverStore } from '../model/content-host';
import type { PackChoice } from '../model/pack';
import { compatibilityQuery, curseforgeKeyQuery } from './options';
import { useServerSoftware } from './software';

const NO_FOLDERS: Folder[] = [];

export function useServerFolders(server: Server): Folder[] | undefined {
  return useServerSoftware(server)?.content.map((kind) => ({ kind }));
}

export function useCurseForgeKey(remote: Remote) {
  return useQuery({
    ...curseforgeKeyQuery(remote.name),
    enabled: remote.state === 'connected',
  });
}

export function useContentCheck(
  server: Server,
  software: string,
  gameVersion: string,
) {
  return useQuery({
    ...compatibilityQuery(server, software, gameVersion),
    enabled: software !== server.software || gameVersion !== server.gameVersion,
  });
}

export function useMissingKey(
  remoteName: string,
  pack: PackChoice | null,
): string | undefined {
  const remote = useRemote(remoteName);
  const curseforge =
    pack?.source.kind === 'project' &&
    pack.source.request.provider === 'curseforge';
  const key = useQuery({
    ...curseforgeKeyQuery(remoteName),
    enabled: curseforge && remote?.state === 'connected',
  }).data;
  return curseforge && remote && lacksKey(key) ? missingKey(remote) : undefined;
}

export function useServerContentCount(server: Server): number | undefined {
  const folders = useServerFolders(server);
  const installed = useInstalled(serverStore(server), folders ?? NO_FOLDERS);
  return folders ? installed.data?.length : undefined;
}
