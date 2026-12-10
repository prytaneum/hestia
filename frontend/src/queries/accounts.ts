import type { QueryClient } from '@tanstack/react-query';
import {
  queryOptions,
  useMutation,
  useMutationState,
  useQuery,
} from '@tanstack/react-query';
import type { Account, AccountLoginBeginResult, LoginMethod } from '../api';
import * as api from '../api/accounts';
import { keys } from './core/keys';
import { mutation } from './core/mutation';

const accountQueries = {
  list: () =>
    queryOptions({
      queryKey: keys.accounts.list(),
      queryFn: () => api.list(),
    }),
};

const gateKeys = () => [
  keys.accounts.all,
  keys.skins.all,
  keys.instances.all,
  keys.sync.all,
];

const accountMutations = {
  loginSisu: () =>
    mutation<Account | null, void>({
      mutationKey: [...keys.accounts.all, 'login', 'sisu'],
      mutationFn: () => api.loginSisu(),
      invalidates: gateKeys,
    }),
  beginLogin: () =>
    mutation<AccountLoginBeginResult, LoginMethod>({
      mutationKey: [...keys.accounts.all, 'login', 'begin'],
      mutationFn: (method) => api.beginLogin(method),
    }),
  completeLogin: () =>
    mutation<Account, { id: string; code?: string }>({
      mutationKey: [...keys.accounts.all, 'login', 'complete'],
      mutationFn: ({ id, code }) => api.completeLogin(id, code),
      invalidates: gateKeys,
    }),
  switch: () =>
    mutation<Account, string>({
      mutationKey: [...keys.accounts.all, 'switch'],
      mutationFn: (account) => api.switchAccount(account),
      invalidates: () => [keys.accounts.all, keys.skins.all],
    }),
  remove: () =>
    mutation<void, string>({
      mutationKey: [...keys.accounts.all, 'remove'],
      mutationFn: (account) => api.remove(account),
      invalidates: gateKeys,
    }),
};

export function useAccounts() {
  const query = useQuery(accountQueries.list());
  const login = useMutation(accountMutations.loginSisu());
  const beginLogin = useMutation(accountMutations.beginLogin());
  const completeLogin = useMutation(accountMutations.completeLogin());
  const switchAccount = useMutation(accountMutations.switch());
  const remove = useMutation(accountMutations.remove());

  const logins = useMutationState({
    filters: { mutationKey: [...keys.accounts.all, 'login'] },
    select: (m) => m.state.status,
  });
  const signingIn = logins.includes('pending');
  const signInFailed = !signingIn && logins.at(-1) === 'error';

  const accounts = query.data?.accounts ?? [];
  const active =
    accounts.find((a) => a.uuid === query.data?.defaultUuid) ?? accounts[0];

  return {
    accounts,
    active,
    signedIn: active ? !active.needsReauth : false,
    signingIn,
    signInFailed,
    isPending: query.isPending,
    ready: !query.isPending,
    login,
    beginLogin,
    completeLogin,
    switch: switchAccount,
    remove,
  };
}

export async function ensureSignedIn(
  queryClient: QueryClient,
): Promise<boolean> {
  const list = await queryClient.ensureQueryData(accountQueries.list());
  return list.accounts.some((a) => !a.needsReauth);
}
