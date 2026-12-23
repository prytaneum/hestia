import { useQueries, useQuery } from '@tanstack/react-query';

import type { Remote } from '@/api/daemon';
import type { Server } from '@/api/server';
import { useRemote } from '@/features/daemon';

import {
  softwareGameVersionsQuery,
  softwareQuery,
  softwareUpdateQuery,
  softwareVersionsQuery,
} from './options';

export function useSoftwareList(remote: string) {
  return useQuery({ ...softwareQuery(remote), enabled: remote !== '' });
}

export function useServerSoftware({
  remote,
  software,
}: Pick<Server, 'remote' | 'software'>) {
  const link = useRemote(remote);
  return useQuery({
    ...softwareQuery(remote),
    enabled: link?.state === 'connected',
    select: (list) => list.find(({ id }) => id === software) ?? null,
  }).data;
}

export function useSoftwareName(
  server: Pick<Server, 'remote' | 'software'>,
): string {
  return useServerSoftware(server)?.name ?? server.software;
}

export function useSoftwareUpdate(server: Server) {
  const link = useRemote(server.remote);
  return useQuery({
    ...softwareUpdateQuery(server),
    enabled: link?.state === 'connected',
  }).data;
}

export function useSoftwareVersions(
  remote: string,
  software: string,
  game: string,
) {
  return useQuery({
    ...softwareVersionsQuery(remote, software, game),
    enabled: remote !== '' && software !== '' && game !== '',
  });
}

export function useSoftwareGameVersions(remote: string, software: string) {
  return useQuery({
    ...softwareGameVersionsQuery(remote, software),
    enabled: remote !== '' && software !== '',
  });
}

export function useSoftwareNames(remotes: Remote[]): Map<string, string> {
  return useQueries({
    queries: remotes.map((remote) => ({
      ...softwareQuery(remote.name),
      enabled: remote.state === 'connected',
    })),
    combine: (results) =>
      new Map(
        results.flatMap(({ data = [] }) =>
          data.map(({ id, name }) => [id, name] as const),
        ),
      ),
  });
}
