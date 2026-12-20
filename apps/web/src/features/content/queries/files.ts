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

import { fileKey } from '../model/kinds';
import {
  filesQuery,
  instanceKey,
  kindsQuery,
  updatesQuery,
  worldsQuery,
} from './options';

export interface InstalledFile extends ContentFile {
  folder: Folder;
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
    mutationFn: (fileName: string) =>
      contentApi.remove(instanceId, folder, fileName),
    onSettled: useRefresh(instanceId, folder),
  });
}

export function useAddContentFiles(instanceId: string, folder: Folder) {
  return useMutation({
    mutationFn: (paths: string[]) =>
      contentApi.addFiles(instanceId, folder, paths),
    onSettled: useRefresh(instanceId, folder),
  });
}

export function useInstallContent(instanceId: string, folder: Folder) {
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (request: InstallRequest) =>
      contentApi.install(instanceId, folder, request),
    onSettled: useRefresh(instanceId, folder),
  });
}

export function useUpdateInstalled(instanceId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: async (updates: PendingUpdate[]) => {
      for (const { folder, request } of updates) {
        await contentApi.install(instanceId, folder, request);
      }
    },
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: instanceKey(instanceId) }),
  });
}

export type BulkAction = 'enable' | 'disable' | 'remove';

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
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: instanceKey(instanceId) }),
  });
}

export function useOpenContentFolder(instanceId: string) {
  return useMutation({
    mutationFn: (folder: Folder) => contentApi.openFolder(instanceId, folder),
  });
}
