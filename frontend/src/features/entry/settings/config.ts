import type { ConfigEntry } from '@/api';

export interface SetConfig {
  mutate: (entry: ConfigEntry) => void;
  mutateAsync: (entry: ConfigEntry) => Promise<unknown>;
  isPending: boolean;
}

export function configValue(
  config: ConfigEntry[] | undefined,
  key: string,
): string {
  return config?.find((e) => e.key === key)?.value ?? '';
}
