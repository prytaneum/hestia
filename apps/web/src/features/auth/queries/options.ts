import { queryOptions } from '@tanstack/react-query';

import { authApi } from '@/api/auth';

export const authKey = ['auth'] as const;

export const accountsQuery = queryOptions({
  queryKey: [...authKey, 'accounts'],
  queryFn: authApi.accounts,
});

export const activeAccountQuery = queryOptions({
  queryKey: [...authKey, 'active'],
  queryFn: authApi.activeAccount,
});
