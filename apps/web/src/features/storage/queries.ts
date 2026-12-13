import {
  queryOptions,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';
import { useEffect } from 'react';

import { type RelocateMode, storageApi } from '@/api/storage';

const storageKey = ['storage'] as const;

const infoQuery = queryOptions({
  queryKey: [...storageKey, 'info'],
  queryFn: storageApi.info,
  staleTime: Number.POSITIVE_INFINITY,
});

const sizeQuery = queryOptions({
  queryKey: [...storageKey, 'size'],
  queryFn: storageApi.size,
});

const moveStatusQuery = queryOptions({
  queryKey: [...storageKey, 'move'],
  queryFn: storageApi.moveStatus,
  staleTime: Number.POSITIVE_INFINITY,
});

export function useStorageInfo() {
  return useQuery(infoQuery);
}

export function useStorageSize(enabled: boolean) {
  return useQuery({ ...sizeQuery, enabled });
}

export function useMoveStatus() {
  const queryClient = useQueryClient();

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;

    storageApi
      .onMoveProgress((status) =>
        queryClient.setQueryData(moveStatusQuery.queryKey, status),
      )
      .then((fn) => {
        if (cancelled) fn();
        else unlisten = fn;
      });

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [queryClient]);

  return useQuery(moveStatusQuery);
}

export type RelocateTarget =
  | { kind: 'change'; path: string }
  | { kind: 'reset'; path: string };

export function useRelocate() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({
      target,
      mode,
    }: {
      target: RelocateTarget;
      mode: RelocateMode;
    }) =>
      target.kind === 'reset'
        ? storageApi.reset(mode)
        : storageApi.relocate(target.path, mode),
    onSuccess: () => queryClient.invalidateQueries(infoQuery),
  });
}

export function useOpenHome() {
  return useMutation({ mutationFn: storageApi.open });
}

export function useRestart() {
  return useMutation({ mutationFn: storageApi.restart });
}
