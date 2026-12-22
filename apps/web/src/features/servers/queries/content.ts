import { useQuery } from '@tanstack/react-query';

import type { Folder } from '@/api/content';
import type { Remote } from '@/api/daemon';
import type { Server } from '@/api/server';
import { useInstalled } from '@/features/content';

import { serverStore } from '../model/content-host';
import { curseforgeKeyQuery } from './options';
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

export function useServerContentCount(server: Server): number | undefined {
  const folders = useServerFolders(server);
  const installed = useInstalled(serverStore(server), folders ?? NO_FOLDERS);
  return folders ? installed.data?.length : undefined;
}
