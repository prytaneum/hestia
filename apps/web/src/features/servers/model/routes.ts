import { enumParam } from '@/lib/search-param';

import { DEFAULT_SERVER_SORT, SERVER_SORTS } from './sort';

export const DEFAULT_SERVER_TAB = 'overview';

export function serverTabParam(value: unknown): string | undefined {
  return typeof value === 'string' && value !== DEFAULT_SERVER_TAB
    ? value
    : undefined;
}

export const serverSortParam = enumParam(SERVER_SORTS, DEFAULT_SERVER_SORT);
