import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { instanceApi } from '@/api/instance';
import { multiplayerApi } from '@/api/multiplayer';
import { useSubscription } from '@/hooks/use-subscription';

import { serversQuery } from './options';

export function useMultiplayerEvents() {
  const queryClient = useQueryClient();

  useSubscription(
    useCallback(
      () =>
        multiplayerApi.onJoined(({ instanceId }) =>
          queryClient.invalidateQueries(serversQuery(instanceId)),
        ),
      [queryClient],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        instanceApi.onStatus(({ id, state }) => {
          if (state === 'running' || state === 'exited' || state === 'idle') {
            queryClient.invalidateQueries(serversQuery(id));
          }
        }),
      [queryClient],
    ),
  );
}
