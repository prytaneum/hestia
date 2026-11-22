import { PlugsIcon } from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import type { PluginInfo } from '@/api';
import { Page } from '@/components/page';
import { Bone } from '@/components/skeleton';
import { Thumbnail } from '@/components/ui/thumbnail';
import { m } from '@/paraglide/messages.js';
import { pluginQueries } from '@/queries/plugin';
import { PluginBadges } from './badges';
import { PluginFault } from './fault';
import { PluginSwitch, usePluginSwitch } from './switch';
import { PluginTabs } from './tabs';

function builtinsFirst(plugins: readonly PluginInfo[]): PluginInfo[] {
  return [...plugins].sort(
    (a, b) =>
      Number(b.kind === 'builtin') - Number(a.kind === 'builtin') ||
      (a.name || a.id).localeCompare(b.name || b.id),
  );
}

export function PluginsPage() {
  const { data, isPending } = useQuery(pluginQueries.list());

  return (
    <Page
      title={m['plugin.manager.title']()}
      subtitle={m['plugin.manager.subtitle']()}
      tabs={<PluginTabs />}
      loading={isPending}
      skeleton={<Bone className="h-48" />}
    >
      <ul className="divide-y divide-border border border-border">
        {builtinsFirst(data ?? []).map((plugin) => (
          <PluginRow key={plugin.id} plugin={plugin} />
        ))}
      </ul>
    </Page>
  );
}

function PluginRow({ plugin }: { plugin: PluginInfo }) {
  const state = usePluginSwitch(plugin);

  return (
    <li className="flex items-center gap-4 px-4 py-3">
      <Thumbnail icon={PlugsIcon} size="lg" />
      <div className="min-w-0 flex-1 space-y-0.5">
        <Link
          to="/plugins/$id"
          params={{ id: plugin.id }}
          className="block truncate text-sm font-medium hover:underline"
        >
          {plugin.name || plugin.id}
        </Link>
        <p className="truncate font-mono text-xs text-muted-foreground">
          {plugin.id}
        </p>
        <PluginFault error={state.error} id={state.errorId} />
      </div>
      <div className="flex flex-wrap items-center justify-end gap-1.5">
        <PluginBadges plugin={plugin} />
      </div>
      <PluginSwitch plugin={plugin} state={state} />
    </li>
  );
}
