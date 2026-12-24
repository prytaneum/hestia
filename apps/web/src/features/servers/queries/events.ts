import { type QueryClient, useQueryClient } from '@tanstack/react-query';
import { type AnyRouter, useRouter } from '@tanstack/react-router';
import { useCallback } from 'react';

import { daemonApi } from '@/api/daemon';
import {
  type Server,
  type ServerStatus,
  serverApi,
  serverBackupApi,
  serverContentApi,
  serverPlayerApi,
  serverTaskApi,
} from '@/api/server';
import { useContentCache } from '@/features/content';
import { useSubscription } from '@/hooks/use-subscription';
import { logger } from '@/lib/logger';
import { notify } from '@/lib/notify';

import { outcomeNotice } from '../model/outcome';
import { sameServer, serverKey } from '../model/server-key';
import {
  backupsQuery,
  diskQuery,
  filesKey,
  logFilesQuery,
  orphanedBackupsQuery,
  packQuery,
  packUpdateQuery,
  playersQuery,
  propertiesQuery,
  serversQuery,
  softwareQuery,
  tasksQuery,
  usageQuery,
} from './options';

const log = logger.child({ scope: 'servers' });

function announce(router: AnyRouter, server: Server, next: ServerStatus) {
  const notice = outcomeNotice(server, next);
  if (!notice) return;
  const viewing = !!router.matchRoute({
    to: '/servers/$remote/$serverId',
    params: { remote: server.remote, serverId: server.id },
  });
  notify({ ...notice, onlyIfAway: viewing && notice.level === 'error' });
}

function store(queryClient: QueryClient, server: Server, status: ServerStatus) {
  queryClient.setQueryData(serversQuery(server.remote).queryKey, (prev) =>
    prev?.map((item) =>
      sameServer(item, server) ? { ...item, status } : item,
    ),
  );
}

export function useServerEvents() {
  const queryClient = useQueryClient();
  const router = useRouter();
  const content = useContentCache();

  useSubscription(
    useCallback(
      () =>
        daemonApi.onRemote(({ name, state }) => {
          if (state !== 'connected') return;
          queryClient.invalidateQueries(serversQuery(name));
          queryClient.invalidateQueries(softwareQuery(name));
          queryClient.invalidateQueries(orphanedBackupsQuery(name));
          const servers = queryClient.getQueryData(serversQuery(name).queryKey);
          for (const server of servers ?? []) {
            queryClient.invalidateQueries(backupsQuery(server));
            queryClient.invalidateQueries(playersQuery(server));
            queryClient.invalidateQueries(tasksQuery(server));
          }
        }),
      [queryClient],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        serverApi.onStatus(({ remote, id, ...status }) => {
          const list = serversQuery(remote);
          const servers = queryClient.getQueryData(list.queryKey);
          const server = servers?.find((item) => item.id === id);
          if (!server) {
            queryClient.invalidateQueries(list);
            return;
          }
          const changed = server.status.state !== status.state;
          if (changed) {
            log.debug(
              { remote, id, from: server.status.state, to: status.state },
              'server status changed',
            );
            announce(router, server, status);
          }
          store(queryClient, server, status);
          if (!changed) return;
          if (queryClient.isFetching(list)) queryClient.invalidateQueries(list);
          if (status.state === 'starting') {
            queryClient.setQueryData(usageQuery(server).queryKey, []);
            queryClient.invalidateQueries(logFilesQuery(server));
          }
          if (['running', 'stopped', 'failed'].includes(status.state)) {
            queryClient.invalidateQueries(list);
            queryClient.invalidateQueries(propertiesQuery(server));
            queryClient.invalidateQueries(diskQuery(remote));
            queryClient.invalidateQueries(packQuery(server));
            queryClient.invalidateQueries(packUpdateQuery(server));
            queryClient.invalidateQueries(playersQuery(server));
            queryClient.invalidateQueries(logFilesQuery(server));
            queryClient.invalidateQueries({ queryKey: filesKey(server) });
            content.refresh(serverKey(server));
          }
        }),
      [queryClient, router, content],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        serverBackupApi.onChanged((server) => {
          queryClient.invalidateQueries(backupsQuery(server));
          queryClient.invalidateQueries(orphanedBackupsQuery(server.remote));
        }),
      [queryClient],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        serverPlayerApi.onChanged((server) =>
          queryClient.invalidateQueries(playersQuery(server)),
        ),
      [queryClient],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        serverTaskApi.onChanged((server) =>
          queryClient.invalidateQueries(tasksQuery(server)),
        ),
      [queryClient],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        serverContentApi.onInstallProgress(
          ({ projectId, done, total, ...server }) =>
            content.progress(serverKey(server), projectId, { done, total }),
        ),
      [content],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        serverContentApi.onInstallPlanned(({ projectId, items, ...server }) =>
          content.planned(serverKey(server), projectId, items),
        ),
      [content],
    ),
  );
}
