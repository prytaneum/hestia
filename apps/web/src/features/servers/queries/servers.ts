import {
  type QueryClient,
  useMutation,
  useQueries,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import type { Remote } from '@/api/daemon';
import {
  type NewServer,
  type Server,
  type ServerRef,
  type ServerUpdate,
  serverApi,
} from '@/api/server';
import { useRemote, useRemotes } from '@/features/daemon';
import { logError } from '@/lib/errors';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { isGone } from '../model/errors';
import { sameServer } from '../model/server-key';
import { diskQuery, serversQuery } from './options';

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

function storeServer(queryClient: QueryClient, server: Server) {
  queryClient.setQueryData(serversQuery(server.remote).queryKey, (prev) => {
    if (!prev) return prev;
    const current = prev.find((item) => sameServer(item, server));
    if (!current) return [...prev, server];
    const next = { ...server, status: current.status };
    return prev.map((item) => (item === current ? next : item));
  });
}

export function useCreateServer() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: async ({
      remote,
      server,
    }: {
      remote: string;
      server: NewServer;
    }) => {
      const created = await serverApi.create(remote, server);
      await serverApi.install(created).catch(logError);
      return created;
    },
    onSuccess: (server) => {
      storeServer(queryClient, server);
      queryClient.invalidateQueries(serversQuery(server.remote));
    },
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

async function removeOrGone(server: ServerRef) {
  try {
    await serverApi.remove(server);
  } catch (error) {
    if (!isGone(error)) throw error;
  }
}

export function useRemoveServer() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (server: Server) => removeOrGone(server),
    onSuccess: (_, server) => {
      queryClient.setQueryData(serversQuery(server.remote).queryKey, (prev) =>
        prev?.filter((item) => !sameServer(item, server)),
      );
      notify({
        level: 'success',
        title: m['app.servers.notice.removed']({ name: server.name }),
      });
    },
    onSettled: (_data, _error, server) => {
      queryClient.invalidateQueries(serversQuery(server.remote));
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
