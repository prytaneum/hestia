import type { QueryClient, QueryKey } from '@tanstack/react-query';

import { type ById, withEntry } from './by-id';

export function setEntry<T>(
  queryClient: QueryClient,
  queryKey: QueryKey,
  id: string,
  value: T | null,
): void {
  queryClient.setQueryData<ById<T>>(queryKey, (prev = {}) =>
    withEntry(prev, id, value),
  );
}
