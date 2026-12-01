import { PlugsIcon, WarningCircleIcon } from '@phosphor-icons/react';
import { useMutation, useQuery } from '@tanstack/react-query';
import { Link, useNavigate } from '@tanstack/react-router';
import { Fragment, type ReactNode } from 'react';
import type { PluginInfo } from '@/api';
import { DetailHero } from '@/components/detail-hero';
import { Empty } from '@/components/empty';
import { Bone } from '@/components/skeleton';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { m } from '@/paraglide/messages.js';
import {
  pluginMutations,
  pluginQueries,
  usePluginNamer,
} from '@/queries/plugin';
import {
  AboutLayout,
  DetailSections,
  Facts,
  originLabel,
  PluginBadges,
  PluginCommands,
  PluginEntries,
  PluginFault,
  PluginPaused,
  PluginPermissions,
  PluginSecrets,
  PluginSwitch,
  Readme,
} from './components';
import { usePluginIcon, usePluginSwitch } from './hooks';

export type PluginTab = 'overview' | 'permissions' | 'commands';

export function PluginDetailPage({
  id,
  tab,
  onTabChange,
}: {
  id: string;
  tab: PluginTab;
  onTabChange: (tab: PluginTab) => void;
}) {
  const { data, isPending } = useQuery(pluginQueries.list());
  const plugin = data?.find((candidate) => candidate.id === id);

  if (isPending) {
    return (
      <div className="space-y-4 p-6">
        <Bone className="h-8 w-64" />
        <Bone className="h-40" />
      </div>
    );
  }

  if (!plugin) {
    return (
      <Empty className="h-full" icon={WarningCircleIcon}>
        {m['plugin.manager.missing']()}
      </Empty>
    );
  }

  return (
    <PluginDetail
      plugin={plugin}
      everyone={data ?? []}
      tab={tab}
      onTabChange={onTabChange}
    />
  );
}

function tabsOf(plugin: PluginInfo): PluginTab[] {
  if (plugin.kind === 'builtin') return ['overview'];
  return plugin.commands.length > 0
    ? ['overview', 'permissions', 'commands']
    : ['overview', 'permissions'];
}

const TAB_LABEL = {
  overview: m['plugin.manager.detail.tabs.overview'],
  permissions: m['plugin.manager.grant.permissions.title'],
  commands: m['plugin.manager.commands.title'],
} as const satisfies Record<PluginTab, () => string>;

function PluginLinks({ ids }: { ids: string[] }) {
  const nameOf = usePluginNamer();
  if (ids.length === 0) return m['plugin.manager.detail.none']();
  return ids.map((id, index) => (
    <Fragment key={id}>
      {index > 0 && ', '}
      <Link
        to="/plugins/installed/$id"
        params={{ id }}
        search={{}}
        className="underline decoration-border underline-offset-2 hover:decoration-foreground"
      >
        {nameOf(id)}
      </Link>
    </Fragment>
  ));
}

function PluginDetail({
  plugin,
  everyone,
  tab,
  onTabChange,
}: {
  plugin: PluginInfo;
  everyone: PluginInfo[];
  tab: PluginTab;
  onTabChange: (tab: PluginTab) => void;
}) {
  const navigate = useNavigate();
  const state = usePluginSwitch(plugin);
  const icon = usePluginIcon(plugin);
  const readme = useQuery({
    ...pluginQueries.readme(plugin.id),
    enabled: plugin.hasReadme,
  });
  const remove = useMutation({
    ...pluginMutations.remove(plugin.id),
    meta: { notify: false },
  });
  const name = plugin.name || plugin.id;
  const tabs = tabsOf(plugin);
  const shown = tabs.includes(tab) ? tab : 'overview';
  const neededBy = everyone
    .filter((other) => other.requires.includes(plugin.id))
    .map((other) => other.id);

  const facts: [string, ReactNode][] = [
    [
      m['plugin.manager.detail.id'](),
      <span key="id" className="font-mono">
        {plugin.id}
      </span>,
    ],
    [
      m['plugin.manager.detail.version'](),
      <span key="version" className="font-mono">
        {plugin.version}
      </span>,
    ],
    [m['plugin.manager.detail.source'](), originLabel(plugin.source)],
    [
      m['plugin.manager.detail.requires'](),
      <PluginLinks key="requires" ids={plugin.requires} />,
    ],
    [
      m['plugin.manager.detail.requiredBy'](),
      <PluginLinks key="required-by" ids={neededBy} />,
    ],
  ];
  if (plugin.provides) {
    facts.push([
      m['plugin.manager.detail.provides'](),
      <span key="provides" className="font-mono">
        {plugin.provides}
      </span>,
    ]);
  }

  return (
    <div className="flex h-full flex-col">
      <DetailHero
        parentLabel={m['plugin.manager.title']()}
        parentTo="/plugins"
        icon={PlugsIcon}
        iconUrl={icon}
        name={name}
        badges={<PluginBadges plugin={plugin} />}
        actions={
          <>
            {plugin.kind === 'wasm' && (
              <ConfirmDialog
                destructive
                trigger={
                  <Button variant="outline" disabled={state.pending}>
                    {m['plugin.manager.remove.action']()}
                  </Button>
                }
                title={m['plugin.manager.remove.title']({ name })}
                description={m['plugin.manager.remove.description']()}
                confirmLabel={m['plugin.manager.remove.action']()}
                onConfirm={() =>
                  remove.mutate(undefined, {
                    onSuccess: () => navigate({ to: '/plugins' }),
                  })
                }
              />
            )}
            <PluginSwitch plugin={plugin} state={state} labelled />
          </>
        }
      />

      <Tabs
        value={shown}
        onValueChange={(value) => onTabChange(value as PluginTab)}
        className="min-h-0 flex-1 gap-0 p-0"
      >
        {tabs.length > 1 && (
          <TabsList variant="line" className="h-auto gap-6 px-5">
            {tabs.map((value) => (
              <TabsTrigger key={value} value={value}>
                {TAB_LABEL[value]()}
              </TabsTrigger>
            ))}
          </TabsList>
        )}

        <TabsContent value="overview" className="space-y-4 overflow-y-auto p-5">
          <PluginFault error={state.error ?? remove.error} id={state.errorId} />
          {plugin.kind === 'wasm' && <PluginPaused plugin={plugin} />}
          <AboutLayout
            main={
              <Readme
                text={readme.data?.text}
                pending={plugin.hasReadme && readme.isPending}
                summary={plugin.summary}
              />
            }
            aside={<Facts rows={facts} />}
          />
          <DetailSections plugin={plugin.id} />
        </TabsContent>

        {tabs.includes('permissions') && (
          <TabsContent
            value="permissions"
            className="space-y-8 overflow-y-auto p-5"
          >
            <PluginPermissions plugin={plugin} />
            {plugin.entries && (
              <PluginEntries plugin={plugin} scope={plugin.entries} />
            )}
            <PluginSecrets plugin={plugin} />
          </TabsContent>
        )}

        {tabs.includes('commands') && (
          <TabsContent value="commands" className="overflow-y-auto p-5">
            <PluginCommands plugin={plugin} />
          </TabsContent>
        )}
      </Tabs>
    </div>
  );
}
