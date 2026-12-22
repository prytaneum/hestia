import { useQueryClient } from '@tanstack/react-query';
import { useMemo } from 'react';

import type { Planned } from '@/api/content';
import { setEntry } from '@/lib/keyed-query';

import {
  hostKey,
  plansQuery,
  type Transfer,
  transferId,
  transfersQuery,
} from './options';

export function useContentCache() {
  const queryClient = useQueryClient();
  return useMemo(
    () => ({
      progress: (hostId: string, projectId: string, transfer: Transfer) =>
        setEntry(
          queryClient,
          transfersQuery.queryKey,
          transferId(hostId, projectId),
          transfer,
        ),
      planned: (hostId: string, projectId: string, items: Planned[]) =>
        setEntry(
          queryClient,
          plansQuery.queryKey,
          transferId(hostId, projectId),
          items,
        ),
      refresh: (hostId: string) =>
        queryClient.invalidateQueries({ queryKey: hostKey(hostId) }),
    }),
    [queryClient],
  );
}
