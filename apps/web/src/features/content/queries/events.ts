import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { contentApi } from '@/api/content';
import { instanceApi } from '@/api/instance';
import { useSubscription } from '@/hooks/use-subscription';
import { setEntry } from '@/lib/keyed-query';

import {
  instanceKey,
  plansQuery,
  type Transfer,
  transferId,
  transfersQuery,
} from './options';

export function useContentEvents() {
  const queryClient = useQueryClient();

  useSubscription(
    useCallback(
      () =>
        instanceApi.onStatus(({ id, state }) => {
          if (state === 'idle' || state === 'exited') {
            queryClient.invalidateQueries({ queryKey: instanceKey(id) });
          }
        }),
      [queryClient],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        contentApi.onInstallProgress(({ instanceId, projectId, done, total }) =>
          setEntry<Transfer>(
            queryClient,
            transfersQuery.queryKey,
            transferId(instanceId, projectId),
            { done, total },
          ),
        ),
      [queryClient],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        contentApi.onInstallPlanned(({ instanceId, projectId, items }) =>
          setEntry(
            queryClient,
            plansQuery.queryKey,
            transferId(instanceId, projectId),
            items,
          ),
        ),
      [queryClient],
    ),
  );
}
