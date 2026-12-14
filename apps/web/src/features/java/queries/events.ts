import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { type InstallStatus, javaApi } from '@/api/java';
import { useSubscription } from '@/hooks/use-subscription';
import { setEntry } from '@/lib/keyed-query';

import { installsQuery, runtimesQuery, updatesQuery } from './options';

export function useJavaEvents() {
  const queryClient = useQueryClient();

  useSubscription(
    useCallback(
      () =>
        javaApi.onInstallProgress(({ id, ...status }) => {
          const done = status.state === 'completed';
          setEntry<InstallStatus>(
            queryClient,
            installsQuery.queryKey,
            id,
            done ? null : status,
          );
          if (done) {
            queryClient.invalidateQueries(runtimesQuery);
            queryClient.invalidateQueries(updatesQuery);
          }
        }),
      [queryClient],
    ),
  );
}
