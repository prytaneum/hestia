import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { instanceApi } from '@/api/instance';
import { multiplayerApi } from '@/api/multiplayer';
import { useSubscription } from '@/hooks/use-subscription';

import { recentKey } from './options';

export function useLibraryEvents() {
  const queryClient = useQueryClient();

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
        instanceApi.onStatus(({ state }) => {
          if (state === 'running' || state === 'exited') {
            queryClient.invalidateQueries({ queryKey: recentKey });
          }
        }),
      [queryClient],
    ),
  );
}
