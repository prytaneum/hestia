import type { Catalogue } from '../shared/protocol';
import { environment } from './environment';

export type Args = Readonly<Record<string, string | number>>;

function lookup(catalogue: Catalogue, locale: string, key: string, args: Args) {
  if (typeof args.count !== 'number') return catalogue[key];
  const category = new Intl.PluralRules(locale).select(args.count);
  return (
    catalogue[`${key}.${category}`] ??
    catalogue[`${key}.other`] ??
    catalogue[key]
  );
}

/** Falls back from the user's locale to the plugin's default locale, then to the key itself. */
export function t(key: string, args: Args = {}): string {
  const { locale, messages, fallback } = environment();
  const template =
    lookup(messages, locale, key, args) ??
    lookup(fallback.messages, fallback.locale, key, args) ??
    key;
  return template.replace(/\{(\w+)\}/g, (placeholder, name: string) =>
    Object.hasOwn(args, name) ? String(args[name]) : placeholder,
  );
}
