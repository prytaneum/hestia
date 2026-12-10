import { queryOptions, useQuery } from '@tanstack/react-query';

import type { NetworkStatus } from '../api';
import * as api from '../api/net';
import { queryClient } from './core/client';
import { useConnection } from './core/connection';
import { useDaemonEvent } from './core/events';
import { keys } from './core/keys';

const netQueries = {
  status: () =>
    queryOptions({
      queryKey: keys.net.status(),
      queryFn: () => api.status(),
    }),
};

export function useNetwork(): NetworkStatus | undefined {
  const connected = useConnection() === 'connected';
  const query = useQuery({ ...netQueries.status(), enabled: connected });

  useDaemonEvent('net.state', (status) => {
    queryClient.setQueryData(keys.net.status(), status);
  });

  return query.data;
}

export function useOffline(): boolean {
  return useNetwork()?.state === 'offline';
}
