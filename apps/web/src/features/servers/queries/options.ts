import { queryOptions, skipToken } from '@tanstack/react-query';

import type { Usage } from '@/api/core/usage';
import { profilesApi } from '@/api/profiles';
import {
  type Schedule,
  type Server,
  type ServerRef,
  type Stats,
  serverApi,
  serverBackupApi,
  serverContentApi,
  serverFilesApi,
  serverLogApi,
  serverPackApi,
  serverPlayerApi,
  serverTaskApi,
} from '@/api/server';

import { EMPTY_CONSOLE } from '../model/console';
import { serverKey } from '../model/server-key';

const rootKey = ['servers'] as const;
const VERSIONS_STALE_MS = 10 * 60_000;
const PROFILE_STALE_MS = 10 * 60_000;

export const serversQuery = (remote: string) =>
  queryOptions({
    queryKey: [...rootKey, 'list', remote],
    queryFn: () => serverApi.list(remote),
  });

export const softwareQuery = (remote: string) =>
  queryOptions({
    queryKey: [...rootKey, 'software', remote],
    queryFn: () => serverApi.software(remote),
    staleTime: VERSIONS_STALE_MS,
  });

export const inspectQuery = (remote: string, path: string) =>
  queryOptions({
    queryKey: [...rootKey, 'inspect', remote, path],
    queryFn: () => serverApi.inspect(remote, path),
    staleTime: 0,
    gcTime: 0,
  });

export const softwareVersionsQuery = (
  remote: string,
  software: string,
  game: string,
) =>
  queryOptions({
    queryKey: [...rootKey, 'software-versions', remote, software, game],
    queryFn: () => serverApi.softwareVersions(remote, software, game),
    staleTime: VERSIONS_STALE_MS,
  });

export const softwareGameVersionsQuery = (remote: string, software: string) =>
  queryOptions({
    queryKey: [...rootKey, 'software-game-versions', remote, software],
    queryFn: () => serverApi.softwareGameVersions(remote, software),
    staleTime: VERSIONS_STALE_MS,
  });

export const curseforgeKeyQuery = (remote: string) =>
  queryOptions({
    queryKey: [...rootKey, 'curseforge-key', remote],
    queryFn: () => serverContentApi.curseforgeKey(remote),
  });

export const softwareUpdateQuery = (server: Server) =>
  queryOptions({
    queryKey: [
      ...rootKey,
      'software-update',
      serverKey(server),
      server.software,
      server.gameVersion,
      server.softwareVersion,
    ],
    queryFn: () => serverApi.softwareUpdate(server),
    staleTime: VERSIONS_STALE_MS,
  });

export const compatibilityQuery = (
  server: ServerRef,
  software: string,
  gameVersion: string,
) =>
  queryOptions({
    queryKey: [
      ...rootKey,
      'compatibility',
      serverKey(server),
      software,
      gameVersion,
    ],
    queryFn: () => serverContentApi.check(server, software, gameVersion),
    staleTime: 0,
  });

export const propertiesQuery = (server: ServerRef) =>
  queryOptions({
    queryKey: [...rootKey, 'properties', serverKey(server)],
    queryFn: () => serverApi.properties(server),
    staleTime: 0,
  });

export const packQuery = (server: ServerRef) =>
  queryOptions({
    queryKey: [...rootKey, 'pack', serverKey(server)],
    queryFn: () => serverPackApi.get(server),
  });

export const packUpdateQuery = (server: ServerRef) =>
  queryOptions({
    queryKey: [...rootKey, 'pack-update', serverKey(server)],
    queryFn: () => serverPackApi.available(server),
    staleTime: VERSIONS_STALE_MS,
  });

export const playersQuery = (server: ServerRef) =>
  queryOptions({
    queryKey: [...rootKey, 'players', serverKey(server)],
    queryFn: () => serverPlayerApi.list(server),
  });

export const playerDetailsQuery = (server: ServerRef, player: string) =>
  queryOptions({
    queryKey: [...playersQuery(server).queryKey, player],
    queryFn: () => serverPlayerApi.details(server, player),
  });

export const profileQuery = (name: string | null) =>
  queryOptions({
    queryKey: [...rootKey, 'profile', name],
    queryFn: name ? () => profilesApi.find(name) : skipToken,
    staleTime: PROFILE_STALE_MS,
    retry: false,
  });

export const backupsQuery = (server: ServerRef) =>
  queryOptions({
    queryKey: [...rootKey, 'backups', serverKey(server)],
    queryFn: () => serverBackupApi.list(server),
  });

export const orphanedBackupsQuery = (remote: string) =>
  queryOptions({
    queryKey: [...rootKey, 'orphaned-backups', remote],
    queryFn: () => serverBackupApi.orphaned(remote),
  });

export const restoreKey = (server: ServerRef) =>
  [...rootKey, 'restore', serverKey(server)] as const;

export const tasksQuery = (server: ServerRef) =>
  queryOptions({
    queryKey: [...rootKey, 'tasks', serverKey(server)],
    queryFn: () => serverTaskApi.list(server),
  });

export const schedulePreviewQuery = (
  remote: string,
  schedule: Schedule | null,
) =>
  queryOptions({
    queryKey: [...rootKey, 'schedule-preview', remote, schedule],
    queryFn: schedule
      ? () => serverTaskApi.preview(remote, schedule)
      : skipToken,
    staleTime: 0,
    retry: false,
  });

export const filesKey = (server: ServerRef) =>
  [...rootKey, 'files', serverKey(server)] as const;

export const filesQuery = (server: ServerRef, path: string) =>
  queryOptions({
    queryKey: [...filesKey(server), 'list', path],
    queryFn: () => serverFilesApi.list(server, path),
    staleTime: 0,
  });

export const diskQuery = (remote: string) =>
  queryOptions({
    queryKey: [...rootKey, 'disk', remote],
    queryFn: () => serverApi.diskUsage(remote),
  });

export const consoleQuery = (server: ServerRef) =>
  queryOptions({
    queryKey: [...rootKey, 'console', serverKey(server)],
    queryFn: () => EMPTY_CONSOLE,
    staleTime: Number.POSITIVE_INFINITY,
  });

export const logFilesQuery = (server: ServerRef) =>
  queryOptions({
    queryKey: [...rootKey, 'log-files', serverKey(server)],
    queryFn: () => serverLogApi.files(server),
    staleTime: 0,
  });

export const logTextQuery = (server: ServerRef, path: string | null) =>
  queryOptions({
    queryKey: [...rootKey, 'log-text', serverKey(server), path],
    queryFn: path ? () => serverLogApi.read(server, path) : skipToken,
    staleTime: 0,
    gcTime: 0,
  });

export const iconQuery = (server: Server) =>
  queryOptions({
    queryKey: [
      ...rootKey,
      'icon',
      serverKey(server),
      server.icon?.kind === 'image' ? server.icon.key : null,
    ],
    queryFn: () => serverApi.icon(server),
    staleTime: Number.POSITIVE_INFINITY,
  });

export const javaVersionsQuery = (server: Server) =>
  queryOptions({
    queryKey: [
      ...rootKey,
      'java-versions',
      serverKey(server),
      server.software,
      server.gameVersion,
    ],
    queryFn: () => serverApi.javaVersions(server),
    staleTime: VERSIONS_STALE_MS,
  });

export const statsQuery = (remote: string) =>
  queryOptions({
    queryKey: [...rootKey, 'stats', remote],
    queryFn: (): Stats | null => null,
    staleTime: Number.POSITIVE_INFINITY,
  });

export const usageQuery = (server: ServerRef) =>
  queryOptions({
    queryKey: [...rootKey, 'usage', serverKey(server)],
    queryFn: (): Usage[] => [],
    staleTime: Number.POSITIVE_INFINITY,
  });
