import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { authApi } from '@/api/auth';
import { firstPage, type Page } from '@/api/pagination';

import { accountsQuery, activeAccountQuery, authKey } from './options';

export function useAccounts(page: Page = firstPage) {
  return useQuery(accountsQuery(page));
}

export function useActiveAccount() {
  return useQuery(activeAccountQuery);
}

export function useInvalidateAuth() {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: authKey });
}

export function useSetActiveAccount() {
  const invalidate = useInvalidateAuth();
  return useMutation({ mutationFn: authApi.setActive, onSettled: invalidate });
}

export function useRemoveAccount() {
  const invalidate = useInvalidateAuth();
  return useMutation({ mutationFn: authApi.remove, onSettled: invalidate });
}
