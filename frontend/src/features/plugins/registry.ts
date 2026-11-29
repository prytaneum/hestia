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

// Only Hestia's trusted in-process code registers a component; plugin pages come from their manifest.
export function registerPage(
  page: PageContribution & { component: ComponentType },
): void {
  builtinPages.set(`${page.plugin}/${page.id}`, page);
}

function inScope(plugin: PluginInfo, entry: EntryRef): boolean {
  return Boolean(plugin.entries?.all || plugin.entries?.ids.includes(entry.id));
}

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
