import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { daemonApi, type Remote } from '@/api/daemon';
import { useSubscription } from '@/hooks/use-subscription';

import { remotesQuery, statusQuery } from './options';

function patched(remotes: Remote[], next: Remote): Remote[] {
  return remotes.some((remote) => remote.name === next.name)
    ? remotes.map((remote) => (remote.name === next.name ? next : remote))
    : [...remotes, next];
}

export function useDaemonEvents() {
  const queryClient = useQueryClient();

  useSubscription(
    useCallback(
      () =>
        daemonApi.onRemote((next) => {
          queryClient.setQueryData(
            remotesQuery.queryKey,
            (prev) => prev && patched(prev, next),
          );
          if (next.local) queryClient.invalidateQueries(statusQuery);
        }),
      [queryClient],
    ),
  );
}
