import { call, invokeCommand } from './core/ipc';
import type {
  Account,
  AccountListResult,
  AccountLoginBeginResult,
  LoginMethod,
} from './types/accounts';

export function loginSisu(): Promise<Account | null> {
  return invokeCommand<Account | null>('account_login_sisu');
}

export function beginLogin(
  method: LoginMethod = 'sisu',
): Promise<AccountLoginBeginResult> {
  return call('account.login.begin', { method });
}

export function completeLogin(id: string, code = ''): Promise<Account> {
  return call('account.login.complete', { id, code });
}

export function list(): Promise<AccountListResult> {
  return call('account.list');
}

export function switchAccount(account: string): Promise<Account> {
  return call('account.switch', { account });
}

export async function remove(account: string): Promise<void> {
  await call('account.remove', { account });
}
