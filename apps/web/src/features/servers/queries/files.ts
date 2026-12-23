import {
  type QueryClient,
  useMutation,
  useQueries,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import { type RemoteFile, type ServerRef, serverFilesApi } from '@/api/server';
import { isAppError } from '@/lib/errors';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import {
  decodeFile,
  type FileMove,
  fileName,
  joinPath,
  localFileName,
  parentPath,
} from '../model/files';
import { serverKey } from '../model/server-key';
import { workspaceStore } from '../store';
import { filesKey, filesQuery } from './options';

const { change, forget, move: relocate } = workspaceStore.actions;

const failsWith = (error: unknown, code: string) =>
  isAppError(error) && error.code === `server.${code}`;

export function useFileTree(server: ServerRef, expanded: string[]) {
  const paths = ['', ...expanded];
  const results = useQueries({
    queries: paths.map((path) => filesQuery(server, path)),
  });
  return {
    root: results[0],
    folders: new Map(
      results.map(({ data, error }, index) => [
        paths[index],
        { files: data, error },
      ]),
    ),
  };
}

function refresh(queryClient: QueryClient, server: ServerRef) {
  return queryClient.invalidateQueries({
    queryKey: [...filesKey(server), 'list'],
  });
}

function refreshAll(queryClient: QueryClient, server: ServerRef) {
  return queryClient.invalidateQueries({ queryKey: filesKey(server) });
}

export function useRefreshFiles(server: ServerRef) {
  const queryClient = useQueryClient();
  return () => refreshAll(queryClient, server);
}

export interface UploadPlan {
  folder: string;
  paths: string[];
}

export function useUploadClashes(server: ServerRef) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({ folder, paths }: UploadPlan) => {
      const files = await queryClient.fetchQuery(filesQuery(server, folder));
      const taken = new Set(files.map(({ name }) => name.toLowerCase()));
      return paths
        .map(localFileName)
        .filter((name) => taken.has(name.toLowerCase()));
    },
  });
}

export function useUploadFiles(server: ServerRef) {
  const queryClient = useQueryClient();
  const key = serverKey(server);
  const stopping = () =>
    workspaceStore.get().workspaces[key]?.upload?.stopping ?? false;

  return useMutation({
    mutationFn: async ({ folder, paths }: UploadPlan) => {
      const uploaded: string[] = [];
      const failures: unknown[] = [];
      for (const [done, path] of paths.entries()) {
        if (stopping()) break;
        const name = localFileName(path);
        change(server, (workspace) => ({
          ...workspace,
          upload: { name, done, total: paths.length, stopping: false },
        }));
        try {
          await serverFilesApi.upload(server, folder, path);
          uploaded.push(joinPath(folder, name));
        } catch (error) {
          failures.push(error);
        }
      }
      if (failures.length > 0) throw failures[0];
      return uploaded;
    },
    onSettled: () => {
      change(server, (workspace) => ({ ...workspace, upload: null }));
      return refreshAll(queryClient, server);
    },
  });
}

export function useDownloadFile(server: ServerRef) {
  return useMutation({
    mutationFn: ({ path, target }: { path: string; target: string }) =>
      serverFilesApi.download(server, path, target),
    onSuccess: (_, { path }) =>
      notify({
        level: 'success',
        title: m['app.servers.files.downloaded']({ name: fileName(path) }),
      }),
  });
}

export function useDownloadFiles(server: ServerRef) {
  return useMutation({
    mutationFn: ({ files, folder }: { files: RemoteFile[]; folder: string }) =>
      serverFilesApi.downloadAll(
        server,
        files.map(({ path, directory }) => ({ path, directory })),
        folder,
      ),
    onSuccess: (_, { files }) =>
      notify({
        level: 'success',
        title: m['app.servers.files.downloaded_count']({
          count: files.length,
        }),
      }),
  });
}

export function useCreateFolder(server: ServerRef) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (path: string) => serverFilesApi.createFolder(server, path),
    onSuccess: () => refresh(queryClient, server),
  });
}

export function useCreateFile(server: ServerRef) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: async (path: string) => {
      const files = await serverFilesApi.list(server, parentPath(path));
      const name = fileName(path).toLowerCase();
      if (files.some((file) => file.name.toLowerCase() === name)) {
        throw {
          code: 'server.file_exists',
          params: { path },
          detail: `${path} already exists`,
        };
      }
      await serverFilesApi.write(server, path, '');
    },
    onSuccess: () => refresh(queryClient, server),
  });
}

async function moveAll(server: ServerRef, moves: FileMove[]) {
  for (const move of moves) {
    await serverFilesApi.move(server, move.from, move.to);
    relocate(server, move);
  }
}

export function useRenameFile(server: ServerRef) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (move: FileMove) => moveAll(server, [move]),
    onSuccess: () => refresh(queryClient, server),
  });
}

export function useMoveFiles(server: ServerRef) {
  const queryClient = useQueryClient();
  const undo = useMutation({
    mutationFn: (moves: FileMove[]) =>
      moveAll(
        server,
        moves.map(({ from, to }) => ({ from: to, to: from })),
      ),
    onSettled: () => refresh(queryClient, server),
  });

  return useMutation({
    mutationFn: (moves: FileMove[]) => moveAll(server, moves),
    onSuccess: (_, moves) =>
      notify({
        level: 'success',
        title: m['app.servers.files.moved']({
          count: moves.length,
          folder:
            fileName(parentPath(moves[0].to)) || m['app.servers.files.root'](),
        }),
        action: {
          label: m['app.action.undo'](),
          onClick: () => undo.mutate(moves),
        },
      }),
    onSettled: () => refresh(queryClient, server),
  });
}

export function useRemoveFiles(server: ServerRef) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: async (paths: string[]) => {
      for (const path of paths) {
        try {
          await serverFilesApi.remove(server, path);
        } catch (error) {
          if (!failsWith(error, 'file_not_found')) throw error;
        }
        forget(server, path);
      }
    },
    onSettled: () => refresh(queryClient, server),
  });
}

export function useOpenFile(server: ServerRef, path: string, enabled: boolean) {
  return useQuery({
    queryKey: [...filesKey(server), 'text', path],
    queryFn: async () =>
      decodeFile(path, await serverFilesApi.read(server, path)),
    enabled,
    staleTime: Number.POSITIVE_INFINITY,
    gcTime: 0,
  });
}

export function useWriteFile(server: ServerRef) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: ({ path, text }: { path: string; text: string }) =>
      serverFilesApi.write(server, path, text),
    onSuccess: () => refresh(queryClient, server),
  });
}
