import type { ComponentType } from 'react';
import type {
  ActionSpec,
  EntryKind,
  PageSpec,
  PluginInfo,
  WidgetSpec,
} from '@/api';
import { disabledKinds } from './owners';

export interface EntryRef {
  kind: EntryKind;
  id: string;
}

export type PageContribution = PageSpec & {
  plugin: string;
  component?: ComponentType;
};
export type ActionContribution = ActionSpec & { plugin: string };
export type WidgetContribution = WidgetSpec & { plugin: string };

export interface Contributions {
  pages: PageContribution[];
  actions: ActionContribution[];
  widgets: WidgetContribution[];
}

const builtinPages = new Map<string, PageContribution>();

// Built-in pages are Hestia's own trusted code and mount in-process; a plugin's come from its manifest.
export function registerPage(
  page: PageContribution & { component: ComponentType },
): void {
  builtinPages.set(`${page.plugin}/${page.id}`, page);
}

function inScope(plugin: PluginInfo, entry: EntryRef): boolean {
  return Boolean(plugin.entries?.all || plugin.entries?.ids.includes(entry.id));
}

// `entry` is the entry the view shows, or none for the library. A point bound to an entry kind appears only
// beside an entry of that kind the plugin may see; a library action or widget only where there is no entry.
export function contributions(
  plugins: readonly PluginInfo[] | undefined,
  entry?: EntryRef,
): Contributions {
  const off = disabledKinds(plugins);
  const found: Contributions = { pages: [], actions: [], widgets: [] };
  const bound = (kind: EntryKind | undefined, plugin?: PluginInfo) =>
    kind === undefined
      ? !entry
      : entry?.kind === kind &&
        !off.includes(kind) &&
        (!plugin || plugin.kind === 'builtin' || inScope(plugin, entry));
  const target = (spec: ActionSpec | WidgetSpec) =>
    spec.target === 'library' ? undefined : spec.target;

  for (const page of builtinPages.values()) {
    const owner = plugins?.find((plugin) => plugin.id === page.plugin);
    if (plugins && owner?.state !== 'enabled') continue;
    if (page.slot !== 'entry' || bound(page.kind)) found.pages.push(page);
  }
  for (const plugin of plugins ?? []) {
    if (plugin.state !== 'enabled') continue;
    const { pages, actions, widgets } = plugin.contributes;
    for (const page of pages) {
      if (page.slot !== 'entry' || bound(page.kind, plugin)) {
        found.pages.push({ ...page, plugin: plugin.id });
      }
    }
    for (const action of actions) {
      if (bound(target(action), plugin)) {
        found.actions.push({ ...action, plugin: plugin.id });
      }
    }
    for (const widget of widgets) {
      if (bound(target(widget), plugin)) {
        found.widgets.push({ ...widget, plugin: plugin.id });
      }
    }
  }
  return found;
}
