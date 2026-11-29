import { useCallback } from 'react';

import type { QuickPlay, Replace } from '@/api';
import { instanceMutations } from '@/queries/instance';
import { runJobMutation, useIsLaunching } from '@/queries/jobs';

interface LaunchOptions {
  newSession?: boolean;
  quickPlay?: QuickPlay;
  replace?: Replace;
}

const launchJob = instanceMutations.launchAny();

export function useLaunch() {
  const isLaunching = useIsLaunching();
  const launch = useCallback(
    (id: string, options: LaunchOptions = {}) =>
      runJobMutation(launchJob, { id, ...options }),
    [],
  );
  const restart = useCallback(
    (id: string, session: string) =>
      launch(id, { replace: { kind: 'one', session } }),
    [launch],
  );
  return { launch, restart, isLaunching };
}
