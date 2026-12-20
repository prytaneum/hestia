import { useMutation, useQueryClient } from '@tanstack/react-query';

import { type RelocateMode, storageApi } from '@/api/storage';

import { infoQuery } from './options';

export type RelocateTarget =
  | { kind: 'change'; path: string }
  | { kind: 'reset'; path: string };

export function useRelocate() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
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
