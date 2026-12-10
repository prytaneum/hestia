import { queryOptions } from '@tanstack/react-query';
import type { ServerTask } from '../api';
import { tasks as api } from '../api';
import { keys } from './core/keys';
import { mutation } from './core/mutation';

export const tasksQueries = {
  list: (id: string) =>
    queryOptions({
      queryKey: keys.servers.tasks(id),
      queryFn: () => api.list(id),
    }),
};

export const tasksMutations = {
  save: (id: string) =>
    mutation<ServerTask, Partial<ServerTask>>({
      mutationKey: [...keys.servers.tasks(id), 'save'],
      mutationFn: (task) => api.save(id, task),
      invalidates: () => [keys.servers.tasks(id)],
    }),
  remove: (id: string) =>
    mutation<void, string>({
      mutationKey: [...keys.servers.tasks(id), 'remove'],
      mutationFn: (task) => api.remove(id, task),
      invalidates: () => [keys.servers.tasks(id)],
    }),
};
