import { type QueryClient, useQueryClient } from '@tanstack/react-query';
import { useRouter } from '@tanstack/react-router';
import { useCallback } from 'react';

import type { Usage } from '@/api/core/usage';
import {
  type InstanceStatus,
  type LogLine,
  packApi,
  sessionApi,
  transferApi,
} from '@/api/instance';
import { multiplayerApi } from '@/api/multiplayer';
import { useSubscription } from '@/hooks/use-subscription';
import { errorMessage } from '@/lib/errors';
import { setEntry } from '@/lib/keyed-query';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { outcomeNotice } from '../model/outcome';
import { isCrash } from '../model/status';
import { USAGE_CAPACITY } from '../model/usage';
import {
  detailQuery,
  listQuery,
  logsQuery,
  packQuery,
  packUpdateQuery,
  recentKey,
  sharedOptionsQuery,
  statusesQuery,
  usageQuery,
} from './options';

const LOG_CAPACITY = 10_000;

function instanceName(queryClient: QueryClient, id: string) {
  return (
    queryClient.getQueryData(detailQuery(id).queryKey)?.name ??
    queryClient
      .getQueryData(listQuery.queryKey)
      ?.find((instance) => instance.id === id)?.name
  );
}

function useOutcomeNotice() {
  const queryClient = useQueryClient();
  const router = useRouter();

  return useCallback(
    (id: string, next: InstanceStatus) => {
      const prev = queryClient.getQueryData(statusesQuery.queryKey)?.[id];
      const name = instanceName(queryClient, id);
      const notice = name && outcomeNotice(name, prev, next);
      if (!notice) return;
      const viewing = !!router.matchRoute({
        to: '/instances/$instanceId',
        params: { instanceId: id },
      });
      notify({
        ...notice,
        onlyIfAway: viewing && notice.level === 'error',
        action: isCrash(next)
          ? {
              label: m['app.instances.notice.view_logs'](),
              onClick: () =>
                router.navigate({
                  to: '/instances/$instanceId',
                  params: { instanceId: id },
                  search: { tab: 'logs' },
                }),
            }
          : undefined,
      });
    },
    [queryClient, router],
  );
}

export function useInstanceEvents() {
  const queryClient = useQueryClient();
  const announce = useOutcomeNotice();

  useSubscription(
    useCallback(
      () =>
        sessionApi.onStatus(({ id, ...status }) => {
          announce(id, status);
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
            queryClient.invalidateQueries(sharedOptionsQuery);
            queryClient.invalidateQueries({ queryKey: recentKey });
          }
          if (status.state === 'idle' || status.state === 'failed') {
            queryClient.invalidateQueries(listQuery);
            queryClient.invalidateQueries(detailQuery(id));
            queryClient.invalidateQueries(packQuery(id));
            queryClient.invalidateQueries(packUpdateQuery(id));
          }
        }),
      [queryClient, announce],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        multiplayerApi.onJoined(() =>
          queryClient.invalidateQueries({ queryKey: recentKey }),
        ),
      [queryClient],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        packApi.onLinkFailed(({ id, error }) =>
          notify({
            level: 'warning',
            title: m['app.instances.notice.pack_unlinked']({
              name: instanceName(queryClient, id) ?? '',
            }),
            body: errorMessage(error),
          }),
        ),
      [queryClient],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        transferApi.onExported(({ id, path, linksFailed }) =>
          notify({
            level: 'success',
            title: m['app.instances.export.done']({
              name: instanceName(queryClient, id) ?? '',
            }),
            body: linksFailed
              ? m['app.instances.export.embedded_all']()
              : undefined,
            action: {
              label: m['app.instances.export.show'](),
              onClick: () => void transferApi.revealExport(path),
            },
          }),
        ),
      [queryClient],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        sessionApi.onLog(({ id, lines }) =>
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
        sessionApi.onUsage(({ id, usage }) =>
          queryClient.setQueryData<Usage[]>(
            usageQuery(id).queryKey,
            (prev) => prev && [...prev, usage].slice(-USAGE_CAPACITY),
          ),
        ),
      [queryClient],
    ),
  );
}
