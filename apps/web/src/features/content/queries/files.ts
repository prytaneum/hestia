import {
  type QueryClient,
  useMutation,
  useQueries,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import {
  type ContentFile,
  contentApi,
  type Folder,
  type Imported,
  type InstallReport,
  type InstallRequest,
  type Planned,
  type ProjectVersion,
} from '@/api/content';
import { errorMessage } from '@/lib/errors';
import { setEntry } from '@/lib/keyed-query';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { fileNameOf } from '../model/file-name';
import { fileKey, fileKinds, providerLabel } from '../model/kinds';
import {
  filesQuery,
  importKey,
  installKey,
  instanceKey,
  kindsQuery,
  plansQuery,
  type Transfer,
  transferId,
  transfersQuery,
  UPDATE_ALL,
  updateAllKey,
  updatesQuery,
  worldsQuery,
} from './options';

const INSTALL_GC_MS = 30 * 60_000;

export interface InstalledFile extends ContentFile {
  folder: Folder;
}

export interface ContentInstall {
  folder: Folder;
  request: InstallRequest;
  title: string;
  iconUrl?: string | null;
  update?: boolean;
}

export interface ImportFailure {
  path: string;
  error: unknown;
}

export interface ImportResult {
  imported: Imported[];
  failed: ImportFailure[];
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
      const updates = new Map<string, ProjectVersion>();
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

function refreshFolder(
  queryClient: QueryClient,
  instanceId: string,
  folder: Folder,
) {
  queryClient.invalidateQueries(filesQuery(instanceId, folder));
  queryClient.invalidateQueries(updatesQuery(instanceId, folder));
  if (folder.kind === 'world') {
    queryClient.invalidateQueries(worldsQuery(instanceId));
  }
}

function useRefresh(instanceId: string, folder: Folder) {
  const queryClient = useQueryClient();
  return () => refreshFolder(queryClient, instanceId, folder);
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

export function useImportFiles(instanceId: string, world?: string) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationKey: importKey(instanceId),
    mutationFn: async (paths: string[]): Promise<ImportResult> => {
      const result: ImportResult = { imported: [], failed: [] };
      for (const path of paths) {
        try {
          result.imported.push(
            await contentApi.importFile(instanceId, path, world),
          );
        } catch (error) {
          result.failed.push({ path, error });
        }
      }
      return result;
    },
    onSuccess: notifyImported,
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: instanceKey(instanceId) }),
  });
}

function notifyImported({ imported, failed }: ImportResult) {
  const [first] = imported;
  if (first) {
    const linked = imported.filter((item) => item.source !== null).length;
    notify({
      level: 'success',
      title:
        imported.length === 1
          ? m['app.content.notice.added']({ name: first.name })
          : m['app.content.notice.added_many']({
              count: String(imported.length),
            }),
      body:
        imported.length > 1
          ? m['app.content.notice.import_summary']({
              linked: String(linked),
              local: String(imported.length - linked),
            })
          : first.source
            ? m['app.content.notice.import_linked']({
                provider: providerLabel[first.source.provider](),
              })
            : m['app.content.notice.import_local'](),
    });
  }
  const [failure] = failed;
  if (failure) {
    notify({
      level: 'error',
      title:
        failed.length === 1
          ? m['app.content.notice.import_failed']({
              name: fileNameOf(failure.path),
            })
          : m['app.content.notice.import_failed_many']({
              count: String(failed.length),
            }),
      body:
        failed.length === 1
          ? errorMessage(failure.error)
          : failed
              .map(
                ({ path, error }) =>
                  `${fileNameOf(path)}: ${errorMessage(error)}`,
              )
              .join('\n'),
    });
  }
}

function useClearTransfer() {
  const queryClient = useQueryClient();
  return (id: string) => {
    setEntry<Transfer>(queryClient, transfersQuery.queryKey, id, null);
    setEntry<Planned[]>(queryClient, plansQuery.queryKey, id, null);
  };
}

export function useInstallContent(instanceId: string) {
  const queryClient = useQueryClient();
  const clearTransfer = useClearTransfer();
  return useMutation({
    meta: { inlineError: true },
    mutationKey: installKey(instanceId),
    gcTime: INSTALL_GC_MS,
    mutationFn: ({ folder, request }: ContentInstall) =>
      contentApi.install(instanceId, folder, request),
    onSuccess: (report, { title }) => notifyInstalled(report, title),
    onError: (error, { title }) =>
      notify({
        level: 'error',
        title: m['app.content.notice.install_failed']({ name: title }),
        body: errorMessage(error),
      }),
    onSettled: (_report, _error, { folder, request }) => {
      clearTransfer(transferId(instanceId, request.projectId));
      refreshFolder(queryClient, instanceId, folder);
    },
  });
}

function notifyInstalled({ installed, missing }: InstallReport, title: string) {
  const also = installed.filter((name) => name !== title);
  notify({
    level: missing.length > 0 ? 'warning' : 'success',
    title: m['app.content.notice.installed']({ name: title }),
    body:
      missing.length > 0
        ? m['app.content.missing']({ names: missing.join(', ') })
        : also.length > 0
          ? m['app.content.notice.installed_with']({ names: also.join(', ') })
          : undefined,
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

export function useContentCount(instanceId: string) {
  const supported = useContentKinds(instanceId).data;
  const installed = useInstalled(
    instanceId,
    supported ? fileKinds(supported).map((kind) => ({ kind })) : [],
  );
  return supported ? installed.data?.length : undefined;
}
