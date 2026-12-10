import { useMemo } from 'react';
import { usePlugins } from '@/queries/plugin';
import { pluginTab } from '../lib';
import type { EntryRef, PageContribution } from '../lib/registry';
import { useContributions } from './use-contributions';

export interface EntryPage {
  page: PageContribution;
  off: boolean;
}

/** The tabs plugins add to an entry; a turned-off plugin keeps its tab, which says so. */
export function useEntryPages(entry: EntryRef): EntryPage[] {
  const on = useContributions(entry).pages;
  const off = useContributions(entry, 'disabled').pages;
  return useMemo(
    () =>
      [
        ...on.map((page) => ({ page, off: false })),
        ...off.map((page) => ({ page, off: true })),
      ].filter(({ page }) => page.slot === 'entry'),
    [on, off],
  );
}

/** The tab to show: one of a plugin that is gone or no longer reaches the entry falls back to Overview. */
export function useEntryTab<T extends string>(
  entry: EntryRef,
  tab: T,
): T | 'overview' {
  const { list } = usePlugins();
  const pages = useEntryPages(entry);
  if (!tab.startsWith('plugin:') || list === undefined) return tab;
  return pages.some(({ page }) => pluginTab(page.plugin, page.id) === tab)
    ? tab
    : 'overview';
}
