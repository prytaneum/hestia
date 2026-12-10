import { call } from './core/ipc';
import type { JobInfo } from './types/wire';

export function list(): Promise<JobInfo[]> {
  return call('job.list');
}

export async function cancel(id: string): Promise<boolean> {
  const result = await call('job.cancel', { id });
  return result.cancelled;
}
