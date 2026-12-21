import type { Category, ContentTarget, Environment, Sort } from '@/api/content';
import type { Instance } from '@/api/instance';
import { m } from '@/paraglide/messages.js';

const GAME_SUMMARY_LIMIT = 2;

export interface BrowseFilters {
  sort: Sort;
  environment: Environment | null;
  categories: string[];
  hideInstalled: boolean;
}

export const DEFAULT_FILTERS: BrowseFilters = {
  sort: 'relevance',
  environment: null,
  categories: [],
  hideInstalled: false,
};

export const sortLabel: Record<Sort, () => string> = {
  relevance: m['app.content.sort.relevance'],
  downloads: m['app.content.sort.downloads'],
  follows: m['app.content.sort.follows'],
  newest: m['app.content.sort.newest'],
  updated: m['app.content.sort.updated'],
};

export const environmentLabel: Record<Environment, () => string> = {
  client: m['app.content.environment.client'],
  server: m['app.content.environment.server'],
};

const groupLabel: Record<string, () => string> = {
  categories: m['app.content.category_group.categories'],
  features: m['app.content.category_group.features'],
  resolutions: m['app.content.category_group.resolutions'],
  'performance impact': m['app.content.category_group.performance_impact'],
};

export function categoryGroupLabel(group: string | null): string {
  if (group === null) return m['app.content.categories']();
  return groupLabel[group]?.() ?? group;
}

export function groupCategories(
  categories: Category[],
): [string | null, Category[]][] {
  const groups = new Map<string | null, Category[]>();
  for (const category of categories) {
    const list = groups.get(category.group) ?? [];
    list.push(category);
    groups.set(category.group, list);
  }
  return [...groups.entries()].sort(([a], [b]) => {
    if (a === b) return 0;
    if (a === null || a === 'categories') return -1;
    if (b === null || b === 'categories') return 1;
    return a.localeCompare(b);
  });
}

export function activeFilters(filters: BrowseFilters): number {
  return (
    filters.categories.length +
    (filters.environment ? 1 : 0) +
    (filters.hideInstalled ? 1 : 0)
  );
}

export function instanceTarget(instance: Instance | null): ContentTarget {
  if (!instance) return {};
  return { gameVersion: instance.gameVersion, loader: instance.loader };
}

export function gameSummary(versions: string[]): string {
  if (versions.length <= GAME_SUMMARY_LIMIT) return versions.join(', ');
  const shown = versions.slice(-GAME_SUMMARY_LIMIT).reverse().join(', ');
  return `${shown} +${versions.length - GAME_SUMMARY_LIMIT}`;
}
