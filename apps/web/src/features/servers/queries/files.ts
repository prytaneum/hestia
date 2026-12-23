import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { type ServerRef, serverFilesApi } from '@/api/server';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { decodeFile } from '../model/files';
import { filesKey, filesQuery } from './options';

export function useServerFiles(
  server: ServerRef,
  path: string,
  enabled: boolean,
) {
  return useQuery({ ...filesQuery(server, path), enabled });
}

function useRefresh(server: ServerRef) {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: filesKey(server) });
}

export function useUploadFiles(server: ServerRef, folder: string) {
  return useMutation({
    mutationFn: async (paths: string[]) => {
      for (const path of paths) {
        await serverFilesApi.upload(server, folder, path);
      }
    },
    onSettled: useRefresh(server),
  });
}

export function useDownloadFile(server: ServerRef) {
  return useMutation({
    mutationFn: ({ path, target }: { path: string; target: string }) =>
      serverFilesApi.download(server, path, target),
    onSuccess: (_, { path }) =>
      notify({
        level: 'success',
        title: m['app.servers.files.downloaded']({ name: path }),
      }),
  });
}

export function useCreateFolder(server: ServerRef) {
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (path: string) => serverFilesApi.createFolder(server, path),
    onSuccess: useRefresh(server),
  });
}

export function useMoveFile(server: ServerRef) {
  return useMutation({
    meta: { inlineError: true },
    mutationFn: ({ path, to }: { path: string; to: string }) =>
      serverFilesApi.move(server, path, to),
    onSuccess: useRefresh(server),
  });
}

export function useRemoveFile(server: ServerRef) {
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (path: string) => serverFilesApi.remove(server, path),
    onSettled: useRefresh(server),
  });
}

export function useOpenFile(server: ServerRef, path: string) {
  return useQuery({
    queryKey: [...filesKey(server), 'text', path],
    queryFn: async () =>
      decodeFile(path, await serverFilesApi.read(server, path)),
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
    onSuccess: () =>
      queryClient.invalidateQueries({
        queryKey: [...filesKey(server), 'list'],
      }),
  });
}
