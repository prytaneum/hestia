import { queryOptions, useQuery } from '@tanstack/react-query';
import { useEffect } from 'react';

import type { NetworkStatus } from '../api';
import { onTopic } from '../api/core/events';
import * as api from '../api/net';
import { queryClient } from './client';
import { useConnection } from './connection';
import { keys } from './keys';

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

  useEffect(() => {
    const off = onTopic('net.state', (status) => {
      queryClient.setQueryData(keys.net.status(), status);
    });
    return () => {
      off.then((unsubscribe) => unsubscribe()).catch(() => {});
    };
  }, []);

  return query.data;
}

export function useOffline(): boolean {
  return useNetwork()?.state === 'offline';
}
