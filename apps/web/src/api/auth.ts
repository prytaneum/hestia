import { client } from './client';
import type { Page, Paginated } from './pagination';

export interface Account {
  id: string;
  name: string;
  active: boolean;
}

export const authApi = {
  login: () => client.call<Account>('plugin:auth|login'),
  accounts: (page: Page) =>
    client.call<Paginated<Account>>('plugin:auth|accounts', { page }),
  activeAccount: () =>
    client.call<Account | null>('plugin:auth|active_account'),
  setActive: (id: string) =>
    client.call<void>('plugin:auth|set_active', { id }),
  remove: (id: string) =>
    client.call<void>('plugin:auth|remove_account', { id }),
};
