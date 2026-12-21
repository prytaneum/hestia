import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { type Account, authApi } from '@/api/auth';
import { firstPage, type Page } from '@/api/core/pagination';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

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
  return useMutation({
    mutationFn: (account: Account) => authApi.remove(account.id),
    onSuccess: (_, account) =>
      notify({
        level: 'success',
        title: m['app.account.notice.signed_out']({ name: account.name }),
      }),
    onSettled: invalidate,
  });
}
