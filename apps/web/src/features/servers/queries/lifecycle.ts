import { useMutation } from '@tanstack/react-query';

import { type ServerRef, serverApi } from '@/api/server';

import { logStore } from '../store';

export type LifecycleAction = 'install' | 'start' | 'stop' | 'restart' | 'kill';

export function useLifecycle(action: LifecycleAction) {
  return useMutation({
    mutationFn: (server: ServerRef) => serverApi[action](server),
    onMutate: (server) => {
      if (action === 'start' || action === 'restart') {
        logStore.actions.select(server, null);
      }
    },
  });
}
