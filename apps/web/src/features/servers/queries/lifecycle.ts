import { useMutation } from '@tanstack/react-query';

import { type ServerRef, serverApi } from '@/api/server';

export type LifecycleAction = 'install' | 'start' | 'stop' | 'restart' | 'kill';

export function useLifecycle(action: LifecycleAction) {
  return useMutation({
    mutationFn: (server: ServerRef) => serverApi[action](server),
  });
}
