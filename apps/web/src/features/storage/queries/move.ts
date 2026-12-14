import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { storageApi } from '@/api/storage';
import { useSubscription } from '@/hooks/use-subscription';

import { moveStatusQuery } from './options';

export function useMoveStatus() {
  return useQuery(moveStatusQuery);
}

export function useStorageEvents() {
  const queryClient = useQueryClient();

  useSubscription(
    useCallback(
      () =>
        storageApi.onMoveProgress((status) =>
          queryClient.setQueryData(moveStatusQuery.queryKey, status),
        ),
      [queryClient],
    ),
  );
}
