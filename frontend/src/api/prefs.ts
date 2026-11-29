import { invokeCommand } from './core/ipc';

export function list(): Promise<Record<string, unknown>> {
  return invokeCommand<Record<string, unknown>>('prefs_list');
}

export function set(key: string, value: unknown): Promise<void> {
  return invokeCommand<void>('prefs_set', { key, value });
}

export function remove(key: string): Promise<void> {
  return invokeCommand<void>('prefs_remove', { key });
}
