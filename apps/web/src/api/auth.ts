import { client } from './core/transport';
import type { Account } from './generated/desktop';

export type { Account } from './generated/desktop';

export const authApi = {
  login: () => client.call<Account>('auth', 'login'),
  accounts: () => client.call<Account[]>('auth', 'accounts'),
  activeAccount: () => client.call<Account | null>('auth', 'active_account'),
  setActive: (id: string) => client.call<void>('auth', 'set_active', { id }),
  remove: (id: string) => client.call<void>('auth', 'remove_account', { id }),
};
