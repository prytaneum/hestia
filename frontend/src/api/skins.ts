import { call } from './core/ipc';
import type { Skin, SkinListResult, SkinVariant } from './types/accounts';

export function list(account = ''): Promise<SkinListResult> {
  return call('skin.list', { account });
}

export async function add(params: {
  account?: string;
  name?: string;
  variant: SkinVariant;
  data: string;
}): Promise<Skin> {
  return call('skin.add', { account: '', name: '', ...params });
}

export async function update(params: {
  account?: string;
  key: string;
  name: string;
  variant: SkinVariant;
}): Promise<Skin> {
  return call('skin.update', { account: '', ...params });
}

export async function equip(key: string, account = ''): Promise<void> {
  await call('skin.equip', { account, key });
}

export async function remove(key: string): Promise<void> {
  await call('skin.remove', { key });
}

export async function equipCape(cape: string, account = ''): Promise<void> {
  await call('cape.equip', { account, cape });
}

export async function clearCape(account = ''): Promise<void> {
  await call('cape.clear', { account });
}
