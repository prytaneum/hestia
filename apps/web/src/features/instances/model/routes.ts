import { enumParam } from '@/lib/search-param';

import { DEFAULT_SORT, INSTANCE_SORTS } from './sort';

export const DEFAULT_TAB = 'overview';

export function tabParam(value: unknown): string | undefined {
  return typeof value === 'string' && value !== DEFAULT_TAB ? value : undefined;
}

export const sortParam = enumParam(INSTANCE_SORTS, DEFAULT_SORT);
