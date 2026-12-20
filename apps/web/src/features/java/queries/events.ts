import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { type InstallStatus, javaApi } from '@/api/java';
import { useSubscription } from '@/hooks/use-subscription';
import { errorMessage } from '@/lib/errors';
import { setEntry } from '@/lib/keyed-query';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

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
            notify({
              level: 'success',
              title: m['app.settings.java.notice.ready']({
                version: status.runtime.version,
              }),
            });
          }
          if (status.state === 'failed') {
            notify({
              level: 'error',
              title: m['app.settings.java.notice.failed'](),
              body: errorMessage(status.error),
            });
          }
        }),
      [queryClient],
    ),
  );
}
