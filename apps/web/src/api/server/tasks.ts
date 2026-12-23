import { client, type Unlisten } from '../core/transport';
import { request, type Sourced } from '../daemon';
import type {
  NewTask,
  Schedule,
  ServerChangedEvent,
  TaskUpdate,
} from '../generated/daemon';
import type { ServerRef } from './server';

export type {
  Action as TaskAction,
  NewTask,
  Schedule,
  Task,
  TaskUpdate,
} from '../generated/daemon';

export type ServerTasksEvent = Sourced<ServerChangedEvent>;

const TASKS_EVENT = 'server:tasks';

export const serverTaskApi = {
  list: ({ remote, id }: ServerRef) =>
    request(remote, 'GET /v1/servers/{server}/tasks', { server: id }),
  create: ({ remote, id }: ServerRef, task: NewTask) =>
    request(remote, 'POST /v1/servers/{server}/tasks', { server: id }, task),
  update: (remote: string, task: string, update: TaskUpdate) =>
    request(remote, 'PATCH /v1/tasks/{task}', { task }, update),
  remove: (remote: string, task: string) =>
    request(remote, 'DELETE /v1/tasks/{task}', { task }),
  run: (remote: string, task: string) =>
    request(remote, 'POST /v1/tasks/{task}/run', { task }),
  preview: (remote: string, schedule: Schedule) =>
    request(remote, 'POST /v1/schedules/preview', {}, schedule),
  onChanged: (handler: (event: ServerTasksEvent) => void): Promise<Unlisten> =>
    client.listen<ServerTasksEvent>(TASKS_EVENT, handler),
};
