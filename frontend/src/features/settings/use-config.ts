import { useMutation, useQuery } from '@tanstack/react-query';

import { configMutations, configQueries } from '@/queries/config';

export interface ModpackConfig {
  'default-excludes'?: boolean;
  'exclude-files'?: string;
  'force-include-files'?: string;
  'overrides-exclusions'?: string;
}

interface ConfigEntries {
  home?: string;
  autostart?: boolean;
  defaults?: { memory?: string; 'jvm-args'?: string };
  content?: { 'auto-update'?: boolean };
  instance?: { 'multi-session'?: boolean };
  modpack?: ModpackConfig;
  plugins?: { developer?: boolean };
}

export function useConfig() {
  const config = useQuery(configQueries.list());
  const setConfig = useMutation(configMutations.set());

  return {
    entries: (config.data ?? {}) as ConfigEntries,
    pending: config.isPending,
    busy: setConfig.isPending,
    commit: (key: string, value: unknown) => setConfig.mutate({ key, value }),
    save: (key: string, value: unknown) =>
      setConfig.mutateAsync({ key, value }),
  };
}
