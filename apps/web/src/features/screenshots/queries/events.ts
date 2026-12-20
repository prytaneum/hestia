import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { instanceApi } from '@/api/instance';
import { useSubscription } from '@/hooks/use-subscription';

import { screenshotsKey } from './options';

export function useScreenshotEvents() {
  const queryClient = useQueryClient();

  useSubscription(
    useCallback(
      () =>
        instanceApi.onStatus(({ state }) => {
          if (state === 'exited') {
            queryClient.invalidateQueries({ queryKey: screenshotsKey });
          }
        }),
      [queryClient],
    ),
  );
}
