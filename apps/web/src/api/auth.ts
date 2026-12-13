import { client } from './client';
import type { Page, Paginated } from './pagination';

export interface Account {
  id: string;
  name: string;
  active: boolean;
}

export const authApi = {
  login: () => client.call<Account>('auth_login'),
  accounts: (page: Page) =>
    client.call<Paginated<Account>>('auth_accounts', { page }),
  activeAccount: () => client.call<Account | null>('auth_active_account'),
  setActive: (id: string) => client.call<void>('auth_set_active', { id }),
  remove: (id: string) => client.call<void>('auth_remove', { id }),
};
