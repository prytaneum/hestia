import {
  useMutation,
  useQueries,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import {
  type ContentFile,
  contentApi,
  type Folder,
  type InstallRequest,
  type Version,
} from '@/api/content';
import { setEntry } from '@/lib/keyed-query';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { fileKey } from '../model/kinds';
import {
  filesQuery,
  installKey,
  instanceKey,
  kindsQuery,
  type Transfer,
  transferId,
  transfersQuery,
  UPDATE_ALL,
  updateAllKey,
  updatesQuery,
  worldsQuery,
} from './options';

export interface InstalledFile extends ContentFile {
  folder: Folder;
}

export interface ContentInstall {
  request: InstallRequest;
  title: string;
}

export interface PendingUpdate {
  folder: Folder;
  request: InstallRequest;
}

export function useContentKinds(instanceId: string) {
  return useQuery(kindsQuery(instanceId));
}

export function useInstalled(instanceId: string, folders: Folder[]) {
  return useQueries({
    queries: folders.map((folder) => filesQuery(instanceId, folder)),
    combine: (results) => ({
      isPending: results.some((result) => result.isPending),
      error: results.find((result) => result.error)?.error ?? null,
      data: results.every((result) => result.data)
        ? results
            .flatMap((result, index) =>
              (result.data ?? []).map((file) => ({
                ...file,
                folder: folders[index],
              })),
            )
            .sort((a, b) => a.name.localeCompare(b.name))
        : undefined,
    }),
  });
}

export function useInstalledUpdates(
  instanceId: string,
  folders: Folder[],
  enabled: boolean,
) {
  return useQueries({
    queries: folders.map((folder) => ({
      ...updatesQuery(instanceId, folder),
      enabled,
    })),
    combine: (results) => {
      const updates = new Map<string, Version>();
      results.forEach((result, index) => {
        for (const update of result.data ?? []) {
          updates.set(fileKey(folders[index], update.fileName), update.version);
        }
      });
      return updates;
    },
  });
}

export function useContentFiles(
  instanceId: string,
  folder: Folder,
  enabled = true,
) {
  return useQuery({ ...filesQuery(instanceId, folder), enabled });
}

export function useContentUpdates(
  instanceId: string,
  folder: Folder,
  enabled: boolean,
) {
  return useQuery({ ...updatesQuery(instanceId, folder), enabled });
}

function useRefresh(instanceId: string, folder: Folder) {
  const queryClient = useQueryClient();
  return () => {
    queryClient.invalidateQueries(filesQuery(instanceId, folder));
    queryClient.invalidateQueries(updatesQuery(instanceId, folder));
    if (folder.kind === 'world') {
      queryClient.invalidateQueries(worldsQuery(instanceId));
    }
  };
}

export function useToggleContent(instanceId: string, folder: Folder) {
  const queryClient = useQueryClient();
  const refresh = useRefresh(instanceId, folder);
  const { queryKey } = filesQuery(instanceId, folder);
  return useMutation({
    meta: { inlineError: true },
    mutationFn: ({ file, enabled }: { file: ContentFile; enabled: boolean }) =>
      contentApi.toggle(instanceId, folder, file.fileName, enabled),
    onMutate: ({ file, enabled }) =>
      queryClient.setQueryData(queryKey, (prev) =>
        prev?.map((item) =>
          item.fileName === file.fileName ? { ...item, enabled } : item,
        ),
      ),
    onSettled: refresh,
  });
}

export function useRemoveContent(instanceId: string, folder: Folder) {
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (file: ContentFile) =>
      contentApi.remove(instanceId, folder, file.fileName),
    onSuccess: (_, file) =>
      notify({
        level: 'success',
        title: m['app.content.notice.removed']({ name: file.name }),
      }),
    onSettled: useRefresh(instanceId, folder),
  });
}

export function useAddContentFiles(instanceId: string, folder: Folder) {
  return useMutation({
    mutationFn: (paths: string[]) =>
      contentApi.addFiles(instanceId, folder, paths),
    onSuccess: (added) =>
      notify({
        level: 'success',
        title:
          added.length === 1
            ? m['app.content.notice.added']({ name: added[0] })
            : m['app.content.notice.added_many']({
                count: String(added.length),
              }),
      }),
    onSettled: useRefresh(instanceId, folder),
  });
}

function useClearTransfer() {
  const queryClient = useQueryClient();
  return (id: string) =>
    setEntry<Transfer>(queryClient, transfersQuery.queryKey, id, null);
}

export function useInstallContent(instanceId: string, folder: Folder) {
  const refresh = useRefresh(instanceId, folder);
  const clearTransfer = useClearTransfer();
  return useMutation({
    meta: { inlineError: true },
    mutationKey: installKey(instanceId, folder.kind),
    mutationFn: ({ request }: ContentInstall) =>
      contentApi.install(instanceId, folder, request),
    onSuccess: ({ missing }, { title }) =>
      notify({
        level: missing.length > 0 ? 'warning' : 'success',
        title: m['app.content.notice.installed']({ name: title }),
        body:
          missing.length > 0
            ? m['app.content.missing']({ names: missing.join(', ') })
            : undefined,
      }),
    onSettled: (_report, _error, { request }) => {
      clearTransfer(transferId(instanceId, request.projectId));
      refresh();
    },
  });
}

export function useUpdateInstalled(instanceId: string) {
  const queryClient = useQueryClient();
  const clearTransfer = useClearTransfer();
  return useMutation({
    meta: { inlineError: true },
    mutationKey: updateAllKey(instanceId),
    mutationFn: async (updates: PendingUpdate[]) => {
      for (const [index, { folder, request }] of updates.entries()) {
        setEntry<Transfer>(
          queryClient,
          transfersQuery.queryKey,
          transferId(instanceId, UPDATE_ALL),
          { done: index, total: updates.length },
        );
        try {
          await contentApi.install(instanceId, folder, request);
        } finally {
          clearTransfer(transferId(instanceId, request.projectId));
        }
      }
    },
    onSuccess: (_, updates) =>
      notify({
        level: 'success',
        title: m['app.content.notice.updated']({
          count: String(updates.length),
        }),
      }),
    onSettled: () => {
      clearTransfer(transferId(instanceId, UPDATE_ALL));
      queryClient.invalidateQueries({ queryKey: instanceKey(instanceId) });
    },
  });
}

export type BulkAction = 'enable' | 'disable' | 'remove';

const BULK_NOTICE: Record<BulkAction, (params: { count: string }) => string> = {
  enable: m['app.content.notice.enabled_many'],
  disable: m['app.content.notice.disabled_many'],
  remove: m['app.content.notice.removed_many'],
};

export function useBulkContent(instanceId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: async ({
      action,
      files,
    }: {
      action: BulkAction;
      files: InstalledFile[];
    }) => {
      for (const file of files) {
        if (action === 'remove') {
          await contentApi.remove(instanceId, file.folder, file.fileName);
        } else if (file.enabled !== (action === 'enable')) {
          await contentApi.toggle(
            instanceId,
            file.folder,
            file.fileName,
            action === 'enable',
          );
        }
      }
    },
    onSuccess: (_, { action, files }) =>
      notify({
        level: 'success',
        title: BULK_NOTICE[action]({ count: String(files.length) }),
      }),
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: instanceKey(instanceId) }),
  });
}

export function useOpenContentFolder(instanceId: string) {
  return useMutation({
    mutationFn: (folder: Folder) => contentApi.openFolder(instanceId, folder),
  });
}
