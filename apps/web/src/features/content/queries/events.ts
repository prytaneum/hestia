import { useCallback } from 'react';

import { contentApi } from '@/api/content';
import { sessionApi } from '@/api/instance';
import { useSubscription } from '@/hooks/use-subscription';

import { useContentCache } from './host';

export function useContentEvents() {
  const cache = useContentCache();

  useSubscription(
    useCallback(
      () =>
        sessionApi.onStatus(({ id, state }) => {
          if (state === 'idle' || state === 'exited') cache.refresh(id);
        }),
      [cache],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        contentApi.onInstallProgress(({ instanceId, projectId, done, total }) =>
          cache.progress(instanceId, projectId, { done, total }),
        ),
      [cache],
    ),
  );

  useSubscription(
    useCallback(
      () =>
        contentApi.onInstallPlanned(({ instanceId, projectId, items }) =>
          cache.planned(instanceId, projectId, items),
        ),
      [cache],
    ),
  );
}
