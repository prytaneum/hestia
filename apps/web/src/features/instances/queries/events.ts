import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { type InstanceStatus, instanceApi, type LogLine } from '@/api/instance';
import { useSubscription } from '@/hooks/use-subscription';
import { setEntry } from '@/lib/keyed-query';

import { detailQuery, listQuery, logsQuery, statusesQuery } from './options';

const LOG_CAPACITY = 10_000;

export function useInstanceEvents() {
  const queryClient = useQueryClient();

  useSubscription(
    useCallback(
      () =>
        instanceApi.onStatus(({ id, ...status }) => {
          setEntry<InstanceStatus>(
            queryClient,
            statusesQuery.queryKey,
            id,
            status.state === 'idle' ? null : status,
          );
          if (status.state === 'starting') {
            queryClient.setQueryData<LogLine[]>(logsQuery(id).queryKey, []);
          }
          if (status.state === 'running' || status.state === 'exited') {
            queryClient.invalidateQueries(listQuery);
            queryClient.invalidateQueries(detailQuery(id));
          }
        }),
      [queryClient],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        instanceApi.onLog(({ id, lines }) =>
          queryClient.setQueryData<LogLine[]>(
            logsQuery(id).queryKey,
            (prev) => prev && [...prev, ...lines].slice(-LOG_CAPACITY),
          ),
        ),
      [queryClient],
    ),
  );
}
