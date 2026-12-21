import { queryOptions } from '@tanstack/react-query';

import { multiplayerApi } from '@/api/multiplayer';

const multiplayerKey = ['multiplayer'] as const;

export const serversQuery = (instanceId: string) =>
  queryOptions({
    queryKey: [...multiplayerKey, 'servers', instanceId],
    queryFn: () => multiplayerApi.servers(instanceId),
  });
