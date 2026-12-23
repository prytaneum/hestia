import type { Category, Environment, ProviderInfo, Sort } from '@/api/content';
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

export function supportedSort(
  sort: Sort,
  provider: ProviderInfo | undefined,
): Sort {
  return provider?.sorts.includes(sort) ? sort : DEFAULT_FILTERS.sort;
}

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

export function groupCategories(categories: Category[]): CategoryGroup[] {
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

export type CategoryGroup = [string | null, Category[]];

export function pickedCategories(
  groups: CategoryGroup[],
  picked: string[],
): string[][] {
  return groups
    .map(([, items]) =>
      items.map((item) => item.id).filter((id) => picked.includes(id)),
    )
    .filter((ids) => ids.length > 0);
}

export interface ActiveFilter {
  id: string;
  label: string;
  without: BrowseFilters;
}

export function activeFilters({
  filters,
  defaults,
  groups,
  environment,
}: {
  filters: BrowseFilters;
  defaults: BrowseFilters;
  groups: CategoryGroup[];
  environment: boolean;
}): ActiveFilter[] {
  const active: ActiveFilter[] = groups
    .flatMap(([, items]) => items)
    .filter((item) => filters.categories.includes(item.id))
    .map((item) => ({
      id: `category:${item.id}`,
      label: item.name,
      without: {
        ...filters,
        categories: filters.categories.filter((id) => id !== item.id),
      },
    }));
  if (environment && filters.environment !== defaults.environment) {
    active.push({
      id: 'environment',
      label: m['app.content.filter_value']({
        label: m['app.content.environment.label'](),
        value: filters.environment
          ? environmentLabel[filters.environment]()
          : m['app.content.environment.any'](),
      }),
      without: { ...filters, environment: defaults.environment },
    });
  }
  if (filters.hideInstalled) {
    active.push({
      id: 'hide-installed',
      label: m['app.content.hide_installed'](),
      without: { ...filters, hideInstalled: false },
    });
  }
  return active;
}

export function gameSummary(versions: string[]): string {
  if (versions.length <= GAME_SUMMARY_LIMIT) return versions.join(', ');
  const shown = versions.slice(-GAME_SUMMARY_LIMIT).reverse().join(', ');
  return `${shown} +${versions.length - GAME_SUMMARY_LIMIT}`;
}
