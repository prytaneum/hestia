import {
  useMutation,
  useMutationState,
  useQueries,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import {
  type Backup,
  type Server,
  type ServerRef,
  serverBackupApi,
} from '@/api/server';
import { useRemotes } from '@/features/daemon';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { type BackupTarget, isFinished } from '../model/backups';
import {
  backupsQuery,
  orphanedBackupsQuery,
  restoreKey,
  serversQuery,
} from './options';

export function useServerBackups(server: ServerRef, enabled: boolean) {
  return useQuery({ ...backupsQuery(server), enabled });
}

export function useBackupCount(server: ServerRef): number {
  return (
    useQuery({
      ...backupsQuery(server),
      select: ({ backups }) => backups.filter(isFinished).length,
    }).data ?? 0
  );
}

export function useOrphanedBackups(enabled: boolean) {
  const remotes = (useRemotes().data ?? []).filter(
    ({ state }) => state === 'connected',
  );
  return useQueries({
    queries: remotes.map(({ name }) => ({
      ...orphanedBackupsQuery(name),
      enabled,
    })),
    combine: (results) => ({
      isPending: results.some(({ isPending }) => isPending),
      error: results.find(({ error }) => error)?.error ?? null,
      data: results.flatMap(({ data = [] }, index) =>
        data.filter(isFinished).map(
          (backup): BackupTarget => ({
            remote: remotes[index].name,
            backup,
          }),
        ),
      ),
    }),
  });
}

export function useCreateBackup(server: Server) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => serverBackupApi.create(server),
    onSettled: () => queryClient.invalidateQueries(backupsQuery(server)),
  });
}

export function useRestoreBackup(server: Server) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationKey: restoreKey(server),
    mutationFn: (backup: Backup) =>
      serverBackupApi.restore(server.remote, backup.id),
    onSuccess: () =>
      notify({
        level: 'success',
        title: m['app.servers.backups.restored']({ name: server.name }),
      }),
    onSettled: () => {
      queryClient.invalidateQueries(serversQuery(server.remote));
      queryClient.invalidateQueries(backupsQuery(server));
    },
  });
}

export function useRestoringBackup(server: Server): string | undefined {
  return useMutationState({
    filters: { mutationKey: restoreKey(server), status: 'pending' },
    select: ({ state }) => (state.variables as Backup).id,
  }).at(0);
}

export function useServerFromBackup() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: ({
      target: { remote, backup },
      name,
    }: {
      target: BackupTarget;
      name: string;
    }) => serverBackupApi.createServer(remote, backup.id, name),
    onSuccess: async ({ name }, { target }) => {
      notify({
        level: 'success',
        title: m['app.servers.backups.created']({ name }),
      });
      await queryClient.invalidateQueries(serversQuery(target.remote));
    },
  });
}

export function useDownloadBackup() {
  return useMutation({
    mutationFn: ({
      target: { remote, backup },
      path,
    }: {
      target: BackupTarget;
      path: string;
    }) => serverBackupApi.download(remote, backup.id, path),
    onSuccess: () =>
      notify({
        level: 'success',
        title: m['app.servers.backups.downloaded'](),
      }),
  });
}

export function useRemoveBackup() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: ({ remote, backup }: BackupTarget) =>
      serverBackupApi.remove(remote, backup.id),
    onSettled: (_data, _error, { remote }) =>
      queryClient.invalidateQueries(orphanedBackupsQuery(remote)),
  });
}
