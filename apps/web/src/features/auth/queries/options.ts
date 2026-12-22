import { queryOptions } from '@tanstack/react-query';

import { authApi } from '@/api/auth';
import { items, type Page } from '@/api/core/pagination';

export const authKey = ['auth'] as const;

export const accountsQuery = (page: Page) =>
  queryOptions({
    queryKey: [...authKey, 'accounts', page],
    queryFn: () => authApi.accounts(page),
    select: items,
  });

export const activeAccountQuery = queryOptions({
  queryKey: [...authKey, 'active'],
  queryFn: authApi.activeAccount,
});
