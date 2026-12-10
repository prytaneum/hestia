import type { QueryKey, UseMutationOptions } from '@tanstack/react-query';
import type { HestiaError } from '../../api';
import { invalidate, queryClient } from './client';

export const CATALOG_STALE_MS = 5 * 60_000;

export interface MutationSpec<TData, TVariables> {
  mutationKey: QueryKey;
  mutationFn: (variables: TVariables) => Promise<TData>;
  optimistic?: (variables: TVariables) => (() => void) | undefined;
  onSuccess?: (data: TData, variables: TVariables) => void;
  invalidates?: (variables: TVariables) => QueryKey[];
  gcTime?: number;
}

export function optimisticUpdate<T>(
  key: QueryKey,
  update: (previous: T) => T,
): (() => void) | undefined {
  void queryClient.cancelQueries({ queryKey: key });
  const previous = queryClient.getQueryData<T>(key);
  if (!previous) return undefined;
  queryClient.setQueryData<T>(key, update(previous));
  return () => queryClient.setQueryData(key, previous);
}

interface OptimisticContext {
  undo?: () => void;
}

export function mutation<TData = void, TVariables = void>(
  spec: MutationSpec<TData, TVariables>,
): UseMutationOptions<TData, HestiaError, TVariables, OptimisticContext> {
  return {
    mutationKey: spec.mutationKey,
    mutationFn: spec.mutationFn,
    gcTime: spec.gcTime,
    onMutate: spec.optimistic
      ? (variables) => ({ undo: spec.optimistic?.(variables) })
      : undefined,
    onSuccess: spec.onSuccess,
    onError: (_error, _variables, context) => {
      context?.undo?.();
    },
    onSettled: (_data, _error, variables) => {
      for (const key of spec.invalidates?.(variables) ?? []) invalidate(key);
    },
  };
}
