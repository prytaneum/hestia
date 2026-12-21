import type { Page, Paginated } from './core/pagination';
import { client } from './core/transport';

export interface Account {
  id: string;
  name: string;
  active: boolean;
}

export const authApi = {
  login: () => client.call<Account>('auth', 'login'),
  accounts: (page: Page) =>
    client.call<Paginated<Account>>('auth', 'accounts', { page }),
  activeAccount: () => client.call<Account | null>('auth', 'active_account'),
  setActive: (id: string) => client.call<void>('auth', 'set_active', { id }),
  remove: (id: string) => client.call<void>('auth', 'remove_account', { id }),
};
