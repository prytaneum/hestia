import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { daemonApi, type NewRemote, type Remote } from '@/api/daemon';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { localDaemonFound } from '../model/servers-flag';
import { remotesQuery, statusQuery } from './options';

export function useRemotes() {
  const remotes = useQuery(remotesQuery);
  const status = useQuery(statusQuery);
  const local = localDaemonFound(status.data);
  return {
    isPending: remotes.isPending || status.isPending,
    error: remotes.error,
    data: remotes.data?.filter((remote) => !remote.local || local),
  };
}

export function useRemote(name: string): Remote | undefined {
  return useQuery({
    ...remotesQuery,
    select: (remotes) => remotes.find((remote) => remote.name === name),
  }).data;
}

export function useConnectRemote() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (remote: NewRemote) => daemonApi.connect(remote),
    onSuccess: (_, { name }) =>
      notify({
        level: 'success',
        title: m['app.daemon.notice.connected']({ name }),
      }),
    onSettled: () => queryClient.invalidateQueries(remotesQuery),
  });
}

export function useDisconnectRemote() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (name: string) => daemonApi.disconnect(name),
    onSuccess: (_, name) =>
      notify({
        level: 'success',
        title: m['app.daemon.notice.disconnected']({ name }),
      }),
    onSettled: () => queryClient.invalidateQueries(remotesQuery),
  });
}

export function useRetryRemote() {
  return useMutation({ mutationFn: (name: string) => daemonApi.retry(name) });
}
