import { call } from './core/ipc';
import type { ServerTask } from './types/server';

export function list(server: string): Promise<ServerTask[]> {
  return call('server.task.list', { server });
}

export function save(
  server: string,
  task: Partial<ServerTask>,
): Promise<ServerTask> {
  return call('server.task.save', { server, task });
}

export async function remove(server: string, id: string): Promise<void> {
  await call('server.task.remove', { server, id });
}
