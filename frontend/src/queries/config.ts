import { queryOptions, useQuery } from '@tanstack/react-query';
import * as api from '../api/config';
import { keys } from './core/keys';
import { mutation } from './core/mutation';

export const configQueries = {
  list: () =>
    queryOptions({
      queryKey: keys.config.list(),
      queryFn: () => api.list(),
    }),
  value: (key: string) =>
    queryOptions({
      queryKey: keys.config.value(key),
      queryFn: () => api.get(key),
    }),
};

export interface LauncherDefaults {
  memory?: string;
  'jvm-args'?: string;
}

export function launcherDefaults(
  config: Record<string, unknown> | undefined,
): LauncherDefaults {
  return (
    (config as { defaults?: LauncherDefaults } | undefined)?.defaults ?? {}
  );
}

export const configMutations = {
  set: () =>
    mutation<void, { key: string; value: unknown }>({
      mutationKey: [...keys.config.all, 'set'],
      mutationFn: ({ key, value }) => api.set(key, value),
      invalidates: () => [keys.config.all, keys.content.all],
    }),
  moveHome: () =>
    mutation<void, string>({
      mutationKey: [...keys.config.all, 'move-home'],
      mutationFn: (dir) => api.moveHome(dir),
      invalidates: () => [keys.config.all, keys.daemon.all],
    }),
};

export function useMultiSession(): boolean {
  const { data } = useQuery(configQueries.value(MULTI_SESSION_KEY));
  return data === true;
}

export function useSessionsShown(running: number): boolean {
  return useMultiSession() || running > 1;
}

const MULTI_SESSION_KEY = 'instance.multi-session';
