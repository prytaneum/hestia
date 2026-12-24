import { useQuery } from '@tanstack/react-query';

import type { Folder } from '@/api/content';
import type { Server } from '@/api/server';
import { useInstalled, useMissingKey } from '@/features/content';

import { serverStore } from '../model/content-host';
import type { PackChoice } from '../model/pack';
import { compatibilityQuery } from './options';
import { useServerSoftware } from './software';

const NO_FOLDERS: Folder[] = [];

export function useServerFolders(server: Server): Folder[] | undefined {
  return useServerSoftware(server)?.content.map((kind) => ({ kind }));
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

export function useMissingPackKey(remote: string, pack: PackChoice | null) {
  const source = remote ? pack?.source : undefined;
  return useMissingKey(
    remote,
    source?.kind === 'project' ? source.request.provider : undefined,
  );
}

export function useServerContentCount(server: Server): number | undefined {
  const folders = useServerFolders(server);
  const installed = useInstalled(serverStore(server), folders ?? NO_FOLDERS);
  return folders ? installed.data?.length : undefined;
}
