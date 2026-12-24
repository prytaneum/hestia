import type { ProviderInfo } from '@/api/content';
import { m } from '@/paraglide/messages.js';

export function lacksKey({ key }: ProviderInfo): boolean {
  return key !== null && !key.custom && !key.builtIn;
}

export function keyLabel({ key }: ProviderInfo): string {
  if (key?.custom) return m['app.content.key.custom']();
  if (key?.builtIn) return m['app.content.key.built_in']();
  return m['app.content.key.none']();
}
