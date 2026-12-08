import type { EntryKind, PluginInfo } from '@/api';
import { inScope } from '../registry';
import { pluginTab } from './tabs';

const OWN = /^\/plugins\/([a-z0-9-]+)\/[a-z0-9-]+$/;
const ENTRY =
  /^\/(servers|instances)\/([A-Za-z0-9._-]+)(?:\?tab=([a-z0-9-]+|plugin:[a-z0-9-]+\/[a-z0-9-]+))?$/;
const KINDS: Record<string, EntryKind> = {
  servers: 'server',
  instances: 'instance',
};

/**
 * Whether a module may send the user to `path`: its own pages, the library, Hestia's settings and
 * an entry inside its scope, on a built-in tab or one of its own entry pages. Plugin management,
 * accounts and other plugins' pages are never reachable; the whitelist is closed, so an encoded
 * or dotted path matches nothing.
 */
export function mayNavigate(plugin: PluginInfo, path: string): boolean {
  if (path === '/' || path === '/settings') return true;
  if (OWN.exec(path)?.[1] === plugin.id) return true;
  const [, kind, id, tab] = ENTRY.exec(path) ?? [];
  if (!kind || id === '.' || id === '..') return false;
  if (!inScope(plugin, { kind: KINDS[kind], id })) return false;
  return (
    !tab?.startsWith('plugin:') ||
    plugin.contributes.pages.some(
      (page) => page.slot === 'entry' && pluginTab(plugin.id, page.id) === tab,
    )
  );
}
