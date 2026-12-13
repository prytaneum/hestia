import {
  queryOptions,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import { authApi } from '@/api/auth';
import { firstPage, type Page } from '@/api/pagination';
import { toAppError } from '@/lib/errors';

import { authStore } from './store';

const authKey = ['auth'] as const;

const accountsQuery = (page: Page) =>
  queryOptions({
    queryKey: [...authKey, 'accounts', page],
    queryFn: () => authApi.accounts(page),
  });

const activeAccountQuery = queryOptions({
  queryKey: [...authKey, 'active'],
  queryFn: authApi.activeAccount,
});

export function useAccounts(page: Page = firstPage) {
  return useQuery(accountsQuery(page));
}

export function useActiveAccount() {
  return useQuery(activeAccountQuery);
}

function useInvalidateAuth() {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: authKey });
}

export function useLogin() {
  const invalidate = useInvalidateAuth();
  const { loginStarted, loginFinished, loginFailed } = authStore.actions;

  return useMutation({
    mutationFn: authApi.login,
    onMutate: loginStarted,
    onSuccess: loginFinished,
    onError: (error) => {
      const appError = toAppError(error);
      if (appError.code === 'auth.cancelled') loginFinished();
      else loginFailed(appError);
    },
    onSettled: invalidate,
  });
}

export function useSetActiveAccount() {
  return useMutation({
    mutationFn: authApi.setActive,
    onSettled: useInvalidateAuth(),
  });
}

export function useRemoveAccount() {
  return useMutation({
    mutationFn: authApi.remove,
    onSettled: useInvalidateAuth(),
  });
}
