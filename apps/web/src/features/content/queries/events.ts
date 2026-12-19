import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { instanceApi } from '@/api/instance';
import { useSubscription } from '@/hooks/use-subscription';

import { instanceKey } from './options';

export function useContentEvents() {
  const queryClient = useQueryClient();

  useSubscription(
    useCallback(
      () =>
        instanceApi.onStatus(({ id, state }) => {
          if (state === 'idle' || state === 'exited') {
            queryClient.invalidateQueries({ queryKey: instanceKey(id) });
          }
        }),
      [queryClient],
    ),
  );
}
