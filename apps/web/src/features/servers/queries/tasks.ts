import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import {
  type NewTask,
  type Server,
  type ServerRef,
  serverTaskApi,
  type Task,
  type TaskUpdate,
} from '@/api/server';
import { useDebounced } from '@/hooks/use-debounced';

import { type TaskDraft, toSchedule } from '../model/schedule';
import { schedulePreviewQuery, tasksQuery } from './options';

const PREVIEW_DELAY_MS = 250;

export function useServerTasks(server: ServerRef, enabled: boolean) {
  return useQuery({ ...tasksQuery(server), enabled });
}

export function useSchedulePreview(remote: string, draft: TaskDraft) {
  const settled = useDebounced(draft, PREVIEW_DELAY_MS);
  return useQuery({
    ...schedulePreviewQuery(remote, toSchedule(settled)),
    placeholderData: keepPreviousData,
  });
}

export function useSaveTask(server: Server) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: ({ id, task }: { id: string | null; task: NewTask }) =>
      id
        ? serverTaskApi.update(server.remote, id, task)
        : serverTaskApi.create(server, task),
    onSuccess: () => queryClient.invalidateQueries(tasksQuery(server)),
  });
}

export function useToggleTask(server: Server) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({
      id,
      enabled,
    }: { id: string } & Pick<TaskUpdate, 'enabled'>) =>
      serverTaskApi.update(server.remote, id, { enabled }),
    onSettled: () => queryClient.invalidateQueries(tasksQuery(server)),
  });
}

export function useRunTask(server: Server) {
  return useMutation({
    mutationFn: (task: Task) => serverTaskApi.run(server.remote, task.id),
  });
}

export function useRemoveTask(server: Server) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (task: Task) => serverTaskApi.remove(server.remote, task.id),
    onSettled: () => queryClient.invalidateQueries(tasksQuery(server)),
  });
}
