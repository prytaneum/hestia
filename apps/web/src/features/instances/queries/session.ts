import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import {
  type InstanceStatus,
  instanceApi,
  type QuickPlay,
  sessionApi,
} from '@/api/instance';
import { setEntry } from '@/lib/keyed-query';

import type { Statuses } from '../model/status';
import { targetStore } from '../store';
import { logsQuery, statusesQuery } from './options';

export function useInstanceStatuses(): Statuses {
  return useQuery(statusesQuery).data ?? {};
}

export function useInstanceStatus(id: string): InstanceStatus | undefined {
  return useQuery({ ...statusesQuery, select: (statuses) => statuses[id] })
    .data;
}

function useStartMutation(start: (id: string) => Promise<void>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: start,
    onMutate: (id) =>
      setEntry<InstanceStatus>(queryClient, statusesQuery.queryKey, id, {
        state: 'resolving',
      }),
    onError: () => queryClient.invalidateQueries(statusesQuery),
  });
}

export function useLaunchInstance() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, quickPlay }: { id: string; quickPlay?: QuickPlay }) =>
      sessionApi.launch(id, { quickPlay }),
    onMutate: ({ id, quickPlay }) => {
      targetStore.actions.remember(id, quickPlay);
      setEntry<InstanceStatus>(queryClient, statusesQuery.queryKey, id, {
        state: 'resolving',
      });
    },
    onError: () => queryClient.invalidateQueries(statusesQuery),
  });
}

export function useRepairInstance() {
  return useStartMutation(instanceApi.repair);
}

export function useStopInstance() {
  return useMutation({ mutationFn: sessionApi.stop });
}

export function useDismissStatus() {
  const queryClient = useQueryClient();
  return (id: string) => {
    setEntry<InstanceStatus>(queryClient, statusesQuery.queryKey, id, null);
    sessionApi.dismiss(id);
  };
}

export function useInstanceLogs(id: string) {
  return useQuery(logsQuery(id));
}
