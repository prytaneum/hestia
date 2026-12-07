import type { EntryScope } from '@/api';

const OWN = /^\/plugins\/([a-z0-9-]+)\/[a-z0-9-]+$/;
const ENTRY =
  /^\/(?:servers|instances)\/([A-Za-z0-9._-]+)(?:\?tab=[a-z0-9-]+(?::[a-z0-9-]+\/[a-z0-9-]+)?)?$/;

/**
 * Whether a module may send the user to `path`: its own pages, the library, Hestia's settings and
 * an entry inside its scope. Plugin management, accounts and other plugins' pages are never
 * reachable; the whitelist is closed, so an encoded or dotted path matches nothing.
 */
export function mayNavigate(
  plugin: string,
  path: string,
  scope: EntryScope | undefined,
): boolean {
  if (path === '/' || path === '/settings') return true;
  if (OWN.exec(path)?.[1] === plugin) return true;
  const entry = ENTRY.exec(path)?.[1];
  return (
    entry !== undefined &&
    entry !== '.' &&
    entry !== '..' &&
    Boolean(scope?.all || scope?.ids.includes(entry))
  );
}
