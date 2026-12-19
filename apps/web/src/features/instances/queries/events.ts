import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { type InstanceStatus, instanceApi, type LogLine } from '@/api/instance';
import type { Usage } from '@/api/usage';
import { useSubscription } from '@/hooks/use-subscription';
import { setEntry } from '@/lib/keyed-query';

import { USAGE_CAPACITY } from '../model/usage';
import {
  detailQuery,
  listQuery,
  logsQuery,
  packQuery,
  packUpdateQuery,
  statusesQuery,
  usageQuery,
} from './options';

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
            queryClient.setQueryData<Usage[]>(usageQuery(id).queryKey, []);
          }
          if (status.state === 'running' || status.state === 'exited') {
            queryClient.invalidateQueries(listQuery);
            queryClient.invalidateQueries(detailQuery(id));
          }
          if (status.state === 'idle' || status.state === 'failed') {
            queryClient.invalidateQueries(listQuery);
            queryClient.invalidateQueries(detailQuery(id));
            queryClient.invalidateQueries(packQuery(id));
            queryClient.invalidateQueries(packUpdateQuery(id));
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

  useSubscription(
    useCallback(
      () =>
        instanceApi.onUsage(({ id, usage }) =>
          queryClient.setQueryData<Usage[]>(
            usageQuery(id).queryKey,
            (prev) => prev && [...prev, usage].slice(-USAGE_CAPACITY),
          ),
        ),
      [queryClient],
    ),
  );
}
