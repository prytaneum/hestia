import { useMemo } from 'react';
import { usePlugins } from '@/queries/plugin';
import {
  type Contributions,
  contributions,
  type EntryRef,
} from '../lib/registry';

export function useContributions(
  entry?: EntryRef,
  state?: 'enabled' | 'disabled',
): Contributions {
  const { list } = usePlugins();
  const kind = entry?.kind;
  const id = entry?.id;
  return useMemo(
    () => contributions(list, kind && id ? { kind, id } : undefined, state),
    [list, kind, id, state],
  );
}
