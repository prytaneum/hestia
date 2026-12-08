import {
  ArrowClockwiseIcon,
  PlayIcon,
  PowerIcon,
  WarningCircleIcon,
} from '@phosphor-icons/react';
import { useMutation, useQuery } from '@tanstack/react-query';
import type { ContentKind, ServerInfo } from '@/api';
import { DetailHero } from '@/components/detail-hero';
import { Empty } from '@/components/empty';
import { entryIcon } from '@/components/icons';
import { Stat } from '@/components/page';
import { Bone } from '@/components/skeleton';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Spinner } from '@/components/ui/spinner';
import { StatusDot } from '@/components/ui/status-dot';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { WarningNotice } from '@/components/warning-notice';
import {
  ContentInstallDialog,
  serverTarget,
  useEntryInstall,
} from '@/features/content/install';
import { anchor, useAutoTour } from '@/features/onboarding';
import {
  PluginTabPanels,
  PluginTabTriggers,
  type PluginTabValue,
  PluginWidgets,
  useEntryTab,
} from '@/features/plugins';
import { ServerWorlds } from '@/features/servers/components';
import { formatPorts } from '@/features/servers/lib';
import {
  ServerBackupsTab,
  ServerConsoleTab,
  ServerFilesTab,
  ServerSettingsTab,
} from '@/features/servers/tabs';
import {
  busyReason,
  EditionBadge,
  EntryActionsMenu,
  EntryIconMenu,
  EntryJobProgress,
} from '@/features/shared/entry/components';
import { ResourceCards } from '@/features/shared/entry/components/resource-panel';
import {
  EntryContentTab,
  ModpackCard,
  SideCard,
  StatCard,
  useLiveResources,
} from '@/features/shared/entry/detail';
import { useFlavorName } from '@/features/shared/entry/hooks';
import { configValue } from '@/features/shared/entry/settings';
import { agoLabel, bytes } from '@/lib/format';
import { cn } from '@/lib/utils';
import { m } from '@/paraglide/messages.js';
import { entryMutations, entryQueries } from '@/queries/entry';
import { useBusyJob } from '@/queries/jobs';
import { usePlugins } from '@/queries/plugin';
import { serverMutations, serverQueries, useServer } from '@/queries/server';

export type ServerTab =
  | 'overview'
  | 'console'
  | 'content'
  | 'files'
  | 'backups'
  | 'settings'
  | PluginTabValue;

function isRunning(server: ServerInfo): boolean {
  return server.process?.state === 'running';
}

type Server = NonNullable<ReturnType<typeof useServer>['data']>;

interface DetailProps {
  tab: ServerTab;
  onTabChange: (tab: ServerTab) => void;
  contentKind?: ContentKind;
  onContentKindChange: (kind?: ContentKind) => void;
  filesPath: string;
  openFile?: string;
  onFilesNavigate: (path: string) => void;
  onOpenFile: (file?: string) => void;
}

export function ServerDetailPage({
  id,
  ...props
}: DetailProps & { id: string }) {
  const query = useServer(id);

  if (query.isPending) {
    return (
      <div className="space-y-4 p-6">
        <Bone className="h-8 w-64" />
        <Bone className="h-40" />
      </div>
    );
  }

  if (!query.data) {
    return (
      <Empty className="h-full" icon={WarningCircleIcon}>
        {m['server.missing']()}
      </Empty>
    );
  }

  return <ServerDetail server={query.data} {...props} />;
}

function ServerDetail({
  server,
  tab,
  onTabChange,
  contentKind,
  onContentKindChange,
  filesPath,
  openFile,
  onFilesNavigate,
  onOpenFile,
}: DetailProps & { server: Server }) {
  const id = server.id;
  const shownTab = useEntryTab({ kind: 'server', id }, tab);
  const { shown } = usePlugins();
  const withContent = shown('entry.content');
  const withModpack = shown('entry.modpack');
  const info = useQuery(serverQueries.info(id));
  useAutoTour('server', Boolean(info.data));
  const config = useQuery(entryQueries.config('server', id));
  const install = useEntryInstall(server.name, server.accepts ?? []);
  const start = useMutation(serverMutations.start(id));
  const stop = useMutation(entryMutations.stop('server', id));
  const restart = useMutation(serverMutations.restart(id));
  const job = useBusyJob('server', id);
  const flavorName = useFlavorName('server', server.edition, server.flavor);

  const running = isRunning(server);
  const runsOnJava = server.javaMajor != null;
  const ping = useQuery({ ...serverQueries.ping(id), enabled: running });
  const { live, memoryLimitGb } = useLiveResources({
    running,
    config: config.data,
    diskBytes: info.data?.diskBytes,
    diskBreakdown: info.data?.diskBreakdown,
    processId: server.process?.id ?? null,
  });

  const statusTone = !server.ready ? 'warn' : running ? 'on' : 'off';
  const statusLabel = !server.ready
    ? m['app.status.preparing']()
    : running
      ? m['app.status.online']()
      : m['app.status.stopped']();

  return (
    <div className="flex h-full flex-col">
      <DetailHero
        parentLabel={m['app.nav.servers']()}
        parentTo="/servers"
        icon={entryIcon('server')}
        iconUrl={server.iconUrl}
        iconAction={<EntryIconMenu kind="server" id={id} icon={server.icon} />}
        name={server.name}
        busy={job && <EntryJobProgress job={job} name={server.name} />}
        badges={
          <>
            <Badge variant="secondary" className="uppercase">
              {flavorName}
            </Badge>
            <EditionBadge edition={server.edition} />
            <Badge variant="outline" className="font-mono">
              {server.gameVersion}
            </Badge>
            <Badge variant="secondary" className="gap-1.5">
              <StatusDot tone={statusTone} />
              {statusLabel}
            </Badge>
          </>
        }
        actions={
          <>
            <span className="flex items-center gap-2" {...anchor('entry-run')}>
              {running || restart.isPending ? (
                <>
                  <ConfirmDialog
                    trigger={
                      <Button
                        variant="outline"
                        data-icon="inline-start"
                        disabled={
                          stop.isPending || restart.isPending || job !== null
                        }
                        title={job ? busyReason(job) : undefined}
                      >
                        {restart.isPending ? (
                          <Spinner />
                        ) : (
                          <ArrowClockwiseIcon weight="bold" />
                        )}
                        {m['app.action.restart']()}
                      </Button>
                    }
                    title={m['entry.restart.title']({ name: server.name })}
                    description={m['entry.restart.server_description']()}
                    confirmLabel={m['app.action.restart']()}
                    onConfirm={() => restart.mutate()}
                  />
                  <ConfirmDialog
                    trigger={
                      <Button
                        variant="outline"
                        data-icon="inline-start"
                        disabled={stop.isPending || restart.isPending}
                      >
                        <PowerIcon weight="bold" />
                        {m['app.action.stop']()}
                      </Button>
                    }
                    title={m['entry.stop.title']({ name: server.name })}
                    description={m['entry.stop.server_description']()}
                    confirmLabel={m['app.action.stop']()}
                    onConfirm={() => stop.mutate({})}
                  />
                </>
              ) : (
                <Button
                  disabled={!server.ready || start.isPending || job !== null}
                  title={job ? busyReason(job) : undefined}
                  data-icon="inline-start"
                  className="bg-ember text-ember-foreground hover:bg-ember/90"
                  onClick={() => start.mutate()}
                >
                  <PlayIcon weight="fill" />
                  {m['app.action.start']()}
                </Button>
              )}
            </span>
            <EntryActionsMenu
              entry={{ kind: 'server', id, name: server.name, running }}
            />
          </>
        }
      />

      <Tabs
        value={shownTab}
        onValueChange={(value) => onTabChange(value as ServerTab)}
        className="min-h-0 flex-1 gap-0 p-0"
      >
        <TabsList variant="line" className="h-auto gap-6 px-5">
          <TabsTrigger value="overview">
            {m['app.label.overview']()}
          </TabsTrigger>
          <TabsTrigger value="console" {...anchor('server-console')}>
            {m['app.label.console']()}
          </TabsTrigger>
          {withContent && (
            <TabsTrigger value="content">
              {m['app.label.content']()}
            </TabsTrigger>
          )}
          <TabsTrigger value="files">{m['server.files.title']()}</TabsTrigger>
          <TabsTrigger value="backups" {...anchor('server-backups')}>
            {m['app.label.backups']()}
          </TabsTrigger>
          <PluginTabTriggers entry={{ kind: 'server', id }} />
          <TabsTrigger value="settings">
            {m['app.label.settings']()}
          </TabsTrigger>
        </TabsList>

        <TabsContent value="overview" keepMounted className="flex flex-col p-5">
          <div className="grid flex-1 gap-6 lg:grid-cols-[1fr_260px]">
            <div className="flex flex-col gap-5">
              <WarningNotice
                warnings={info.data?.warnings}
                className="w-full"
              />
              {ping.data?.motd && (
                <p className="max-w-2xl text-sm leading-relaxed text-foreground/90">
                  {ping.data.motd}
                </p>
              )}
              <div
                className={cn(
                  'grid gap-3',
                  runsOnJava ? 'grid-cols-3' : 'grid-cols-2',
                )}
              >
                <StatCard
                  value={
                    ping.data
                      ? `${ping.data.playersOnline}/${ping.data.playersMax}`
                      : '—'
                  }
                  label={m['app.label.players']()}
                />
                {runsOnJava && (
                  <StatCard
                    value={memoryLimitGb ? `${memoryLimitGb}G` : '—'}
                    label={m['app.label.memory']()}
                  />
                )}
                <StatCard
                  value={
                    info.data?.diskBytes != null
                      ? bytes(info.data.diskBytes)
                      : '—'
                  }
                  label={m['app.label.disk']()}
                />
              </div>
              <ResourceCards live={live} />
              {server.edition === 'bedrock' && (
                <ServerWorlds
                  id={id}
                  running={running}
                  activeWorld={
                    configValue(config.data, 'level-name') || undefined
                  }
                />
              )}
              <PluginWidgets entry={{ kind: 'server', id }} />
            </div>

            <div className="space-y-4">
              <span className="block" {...anchor('server-details')}>
                <SideCard title={m['app.label.details']()}>
                  <div className="divide-y divide-border">
                    <Stat
                      label={m['app.label.address']()}
                      value={`localhost:${server.gamePort}`}
                    />
                    {server.ports.length > 1 && (
                      <Stat
                        label={m['app.label.ports']()}
                        value={formatPorts(server.ports)}
                      />
                    )}
                    <Stat
                      label={m['app.label.loader']()}
                      value={server.flavor}
                    />
                    <Stat
                      label={m['app.label.version']()}
                      value={server.gameVersion}
                    />
                    {server.javaMajor != null && (
                      <Stat
                        label={m['app.label.java']()}
                        value={server.javaMajor}
                      />
                    )}
                    <Stat
                      label={m['app.label.created']()}
                      value={agoLabel(server.createdUnix)}
                    />
                  </div>
                </SideCard>
              </span>
              {withModpack && (
                <ModpackCard
                  kind="server"
                  id={server.id}
                  name={server.name}
                  flavor={server.flavor}
                  gameVersion={server.gameVersion}
                  running={running}
                />
              )}
            </div>
          </div>
        </TabsContent>

        <TabsContent value="console" className="flex min-h-0 flex-col p-5">
          <ServerConsoleTab id={id} running={running} name={server.name} />
        </TabsContent>

        {withContent && (
          <EntryContentTab
            install={install}
            entry={{
              kind: 'server',
              id,
              flavor: server.flavor,
              gameVersion: server.gameVersion,
            }}
            kinds={server.accepts ?? []}
            kind={contentKind}
            onKindChange={onContentKindChange}
          />
        )}

        <TabsContent value="files" className="flex min-h-0 flex-col p-5">
          <ServerFilesTab
            id={id}
            running={running}
            path={filesPath}
            file={openFile}
            onNavigate={onFilesNavigate}
            onOpenFile={onOpenFile}
          />
        </TabsContent>

        <TabsContent value="backups" className="flex flex-col p-5">
          <ServerBackupsTab id={id} running={running} />
        </TabsContent>

        <PluginTabPanels entry={{ kind: 'server', id }} />

        <TabsContent value="settings" className="p-5">
          <ServerSettingsTab
            server={server}
            config={config.data}
            running={running}
          />
        </TabsContent>
      </Tabs>

      <ContentInstallDialog
        entry={serverTarget(server)}
        files={install.files}
        open={install.open}
        onOpenChange={install.onOpenChange}
      />
    </div>
  );
}
