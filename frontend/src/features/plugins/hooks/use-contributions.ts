import { useMemo } from 'react';
import { usePlugins } from '@/queries/plugin';
import { type Contributions, contributions, type EntryRef } from '../registry';

export function useContributions(entry?: EntryRef): Contributions {
  const { list } = usePlugins();
  const kind = entry?.kind;
  const id = entry?.id;
  return useMemo(
    () => contributions(list, kind && id ? { kind, id } : undefined),
    [list, kind, id],
  );
}
