import {
  keepPreviousData,
  type QueryClient,
  useMutation,
  useQueries,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import type { Remote } from '@/api/daemon';
import type { IconChoice } from '@/api/instance';
import {
  type ImportServer,
  type Server,
  type ServerCopy,
  type ServerRef,
  type ServerUpdate,
  serverApi,
  serverBackupApi,
  serverPackApi,
} from '@/api/server';
import { useRemote, useRemotes } from '@/features/daemon';
import { renderIcon } from '@/features/icons';
import { errorMessage, logError } from '@/lib/errors';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import type { CreateRequest } from '../model/create-form';
import { isGone } from '../model/errors';
import { sameServer } from '../model/server-key';
import { isBusy } from '../model/status';
import { useLifecycle } from './lifecycle';
import {
  diskQuery,
  iconQuery,
  inspectQuery,
  javaVersionsQuery,
  orphanedBackupsQuery,
  serversQuery,
} from './options';

export interface RemoteServers {
  remote: Remote;
  servers: Server[] | undefined;
  isPending: boolean;
  error: unknown;
}

export function useRemoteServers() {
  const remotes = useRemotes();
  const list = remotes.data ?? [];
  const groups = useQueries({
    queries: list.map((remote) => ({
      ...serversQuery(remote.name),
      enabled: remote.state === 'connected',
    })),
    combine: (results): RemoteServers[] =>
      list.map((remote, index) => ({
        remote,
        servers: results[index].data,
        isPending: remote.state !== 'unreachable' && results[index].isPending,
        error: results[index].error,
      })),
  });
  return { isPending: remotes.isPending, error: remotes.error, groups };
}

export function useServer({ remote, id }: ServerRef) {
  const link = useRemote(remote);
  return useQuery({
    ...serversQuery(remote),
    enabled: link?.state === 'connected',
    select: (servers) => servers.find((server) => server.id === id) ?? null,
  });
}

export function useServersOn(remote: string): readonly Server[] {
  const link = useRemote(remote);
  return (
    useQuery({
      ...serversQuery(remote),
      enabled: link?.state === 'connected',
    }).data ?? []
  );
}

export function useInspectServer(remote: string, path: string | null) {
  return useQuery({
    ...inspectQuery(remote, path ?? ''),
    enabled: remote !== '' && path !== null,
    placeholderData: keepPreviousData,
  });
}

function storeServer(queryClient: QueryClient, server: Server) {
  queryClient.setQueryData(serversQuery(server.remote).queryKey, (prev) => {
    if (!prev) return prev;
    const current = prev.find((item) => sameServer(item, server));
    if (!current) return [...prev, server];
    const next = { ...server, status: current.status };
    return prev.map((item) => (item === current ? next : item));
  });
}

async function createServer(
  remote: string,
  request: CreateRequest,
): Promise<Server> {
  if (request.kind === 'pack') {
    return serverApi.createFromPack(remote, request.server);
  }
  const created = await serverApi.create(remote, request.server);
  if (request.packFile === undefined) {
    await serverApi.install(created).catch(logError);
    return created;
  }
  await serverPackApi.import(created, request.packFile).catch((error) =>
    notify({
      level: 'error',
      title: m['app.servers.notice.failed']({ name: created.name }),
      body: errorMessage(error),
    }),
  );
  return created;
}

export function useCreateServer() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: ({
      remote,
      request,
    }: {
      remote: string;
      request: CreateRequest;
    }) => createServer(remote, request),
    onSuccess: (server) => {
      storeServer(queryClient, server);
      queryClient.invalidateQueries(serversQuery(server.remote));
    },
  });
}

export function useImportServer() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: ({
      remote,
      path,
      server,
    }: {
      remote: string;
      path: string;
      server: ImportServer;
    }) => serverApi.import(remote, path, server),
    onSettled: (_data, _error, { remote }) =>
      queryClient.invalidateQueries(serversQuery(remote)),
  });
}

export function useDuplicateServer() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: ({ source, copy }: { source: ServerRef; copy: ServerCopy }) =>
      serverApi.duplicate(source, copy),
    onSettled: (_data, _error, { source }) =>
      queryClient.invalidateQueries(serversQuery(source.remote)),
  });
}

export function useUpdateServer(server: ServerRef) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (update: ServerUpdate) => serverApi.update(server, update),
    onSuccess: (saved) => storeServer(queryClient, saved),
  });
}

export function useJavaVersions(server: Server) {
  return useQuery(javaVersionsQuery(server));
}

export function useIconImage(server: Server) {
  return useQuery({
    ...iconQuery(server),
    enabled: server.icon?.kind === 'image',
  }).data;
}

export function useSetServerIcon(server: ServerRef) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (icon: IconChoice | null) => {
      if (!icon) return serverApi.removeIcon(server);
      if (icon.kind === 'image')
        return serverApi.setIcon(server, icon.png, null);
      const { background, symbol } = icon;
      return serverApi.setIcon(server, await renderIcon(icon), {
        background,
        symbol,
      });
    },
    onSuccess: (saved) => storeServer(queryClient, saved),
  });
}

export function useChangeSoftware(server: ServerRef) {
  const queryClient = useQueryClient();
  const install = useLifecycle('install');
  return useMutation({
    mutationFn: async ({
      backup,
      ...update
    }: Pick<ServerUpdate, 'software' | 'gameVersion' | 'softwareVersion'> & {
      backup: boolean;
    }) => {
      if (backup) await serverBackupApi.create(server);
      return serverApi.update(server, update);
    },
    onSuccess: (saved) => {
      storeServer(queryClient, saved);
      if (!isBusy(saved.status)) install.mutate(saved);
    },
  });
}

async function removeOrGone(server: ServerRef, backups: boolean) {
  try {
    await serverApi.remove(server, backups);
  } catch (error) {
    if (!isGone(error)) throw error;
  }
}

export function useRemoveServer() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: ({ server, backups }: { server: Server; backups: boolean }) =>
      removeOrGone(server, backups),
    onSuccess: (_, { server }) => {
      queryClient.setQueryData(serversQuery(server.remote).queryKey, (prev) =>
        prev?.filter((item) => !sameServer(item, server)),
      );
      notify({
        level: 'success',
        title: m['app.servers.notice.removed']({ name: server.name }),
      });
    },
    onSettled: (_data, _error, { server }) => {
      queryClient.invalidateQueries(serversQuery(server.remote));
      queryClient.invalidateQueries(orphanedBackupsQuery(server.remote));
      queryClient.invalidateQueries(diskQuery(server.remote));
    },
  });
}

export function useOpenServerFolder() {
  return useMutation({
    mutationFn: (server: ServerRef) => serverApi.openFolder(server),
  });
}

export function useServerDisk({ remote, id }: ServerRef) {
  return useQuery({
    ...diskQuery(remote),
    select: ({ servers }) => servers.find((server) => server.id === id)?.size,
  }).data;
}
