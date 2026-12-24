import {
  HardDrivesIcon,
  MagnifyingGlassIcon,
  PlugsConnectedIcon,
} from '@phosphor-icons/react';
import { useState } from 'react';

import type { Project } from '@/api/content';
import type { Remote } from '@/api/daemon';
import { dialogApi } from '@/api/native/dialog';
import type { Server } from '@/api/server';
import { Collection } from '@/components/collection/collection';
import { CollectionFilter } from '@/components/collection/collection-filter';
import type { View } from '@/components/collection/view';
import { ViewToggle } from '@/components/collection/view-toggle';
import { EmptyState } from '@/components/empty-state';
import { ErrorText } from '@/components/error-text';
import { type Option, OptionSelect } from '@/components/option-select';
import { SearchInput } from '@/components/search-input';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { BrowseDialog, kindFilters } from '@/features/content';
import { ConnectDialog, DaemonGate } from '@/features/daemon';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import { serverAddress } from '../model/address';
import type { PackChoice } from '../model/pack';
import {
  SERVER_SORTS,
  type ServerSort,
  sortLabel,
  sortServers,
} from '../model/sort';
import { useChoosePack } from '../queries/pack';
import { type RemoteServers, useRemoteServers } from '../queries/servers';
import { useSoftwareNames } from '../queries/software';
import { useStatsStream } from '../queries/stats';
import { DeletedServersDialog } from './backups-dialogs';
import { CreateDialog } from './create-dialog';
import { DuplicateServerDialog } from './duplicate-dialog';
import { ImportDialog } from './import-dialog';
import { NewServerMenu } from './list-page-new';
import { RemoteHeading } from './list-remote';
import { ServerRow, ServerTile } from './list-tile';
import { PlayDialog } from './play-dialog';
import { TaskDialogs } from './schedule-dialog';
import { RemoveServerDialog } from './server-actions';
import { ServerSettingsDialog } from './settings-dialog';
import { ChangeSoftwareDialog } from './software-change-dialog';

const SKELETON_KEYS = Array.from(
  { length: 5 },
  (_, index) => `skeleton-${index}`,
);

interface ServersPageProps {
  view: View;
  sort: ServerSort;
  software: string | undefined;
  onViewChange: (view: View) => void;
  onSortChange: (sort: ServerSort) => void;
  onSoftwareChange: (software: string | undefined) => void;
}

export function ServersPage(props: ServersPageProps) {
  return (
    <DaemonGate>
      <ServerList {...props} />
    </DaemonGate>
  );
}

function ServerList({
  view,
  sort,
  software,
  onViewChange,
  onSortChange,
  onSoftwareChange,
}: ServersPageProps) {
  const { isPending, error, groups } = useRemoteServers();
  const [query, setQuery] = useState('');
  const [creating, setCreating] = useState(false);
  const [pack, setPack] = useState<PackChoice | null>(null);
  const [browsingPacks, setBrowsingPacks] = useState(false);
  const choose = useChoosePack();
  const [connecting, setConnecting] = useState(false);
  const [importing, setImporting] = useState(false);
  const [restoring, setRestoring] = useState(false);
  const remotes = groups.map(({ remote }) => remote);
  const names = useSoftwareNames(remotes);
  useStatsStream(remotes);

  const create = (next: PackChoice | null) => {
    setPack(next);
    setCreating(true);
  };
  const choosePack = (source: Project | string) =>
    choose.mutate(source, {
      onSuccess: (next) => {
        if (!next) return;
        setBrowsingPacks(false);
        create(next);
      },
    });
  const pickPack = async () => {
    const path = await dialogApi.pickFile(
      m['app.content.pack.import_picker_title'](),
      kindFilters.modpack,
    );
    if (path) choosePack(path);
  };

  const all = groups.flatMap(({ servers }) => servers ?? []);
  const loading = isPending || groups.some((group) => group.isPending);
  const online = remotes.some((remote) => remote.state === 'connected');
  const filters = softwareFilters(all, names);
  const active = filters.some(({ value }) => value === software)
    ? software
    : undefined;
  const matches = (remote: Remote) => (server: Server) =>
    (!active || server.software === active) &&
    matchesQuery(
      query,
      server.name,
      server.gameVersion,
      serverAddress(server, remote),
    );
  const sections = groups.map((group) => ({
    ...group,
    shown:
      group.servers &&
      sortServers(group.servers.filter(matches(group.remote)), sort),
  }));
  const filtering = query.trim() !== '' || active !== undefined;
  const noneMatch =
    filtering && sections.every(({ shown }) => !shown || shown.length === 0);
  const reachable = remotes.every((remote) => remote.state === 'connected');
  const empty = !loading && !error && all.length === 0 && reachable;

  const newMenu = (
    <NewServerMenu
      disabled={!online}
      choosing={choose.isPending}
      onCreate={() => create(null)}
      onBrowsePacks={() => setBrowsingPacks(true)}
      onImportPack={pickPack}
      onImport={() => setImporting(true)}
      onRestore={() => setRestoring(true)}
      onConnect={() => setConnecting(true)}
    />
  );

  return (
    <div className="flex min-h-full flex-col gap-4">
      {!empty && (
        <div className="flex items-center gap-2">
          <SearchInput
            value={query}
            onChange={setQuery}
            placeholder={m['app.servers.search']()}
            className="w-64"
          />
          <div className="ml-auto flex items-center gap-2">
            <OptionSelect
              options={SERVER_SORTS.map((value) => ({
                value,
                label: sortLabel[value](),
              }))}
              value={sort}
              onChange={onSortChange}
              className="w-40"
            />
            <CollectionFilter
              title={m['app.servers.filter.software']()}
              label={m['app.servers.filter.label']()}
              options={filters}
              value={active}
              onChange={onSoftwareChange}
            />
            <ViewToggle view={view} onView={onViewChange} />
            {newMenu}
          </div>
        </div>
      )}
      <ErrorText error={error} />
      {empty ? (
        <EmptyState
          className="flex-1"
          icon={<HardDrivesIcon />}
          title={m['app.servers.empty_title']()}
          description={
            online
              ? m['app.servers.empty_description']()
              : m['app.servers.empty_remote_description']()
          }
          action={
            <>
              {online && newMenu}
              <Button variant="outline" onClick={() => setConnecting(true)}>
                <PlugsConnectedIcon data-icon="inline-start" />
                {m['app.servers.connect_remote']()}
              </Button>
            </>
          }
        />
      ) : noneMatch ? (
        <EmptyState
          icon={<MagnifyingGlassIcon />}
          title={m['app.servers.none_match']()}
        />
      ) : isPending ? (
        <Loading />
      ) : (
        <div className="flex flex-col gap-6">
          {sections
            .filter(({ shown }) => !filtering || (shown?.length ?? 0) > 0)
            .map((section) => (
              <RemoteSection
                key={section.remote.name}
                {...section}
                view={view}
                heading={
                  sections.length > 1 || section.remote.state !== 'connected'
                }
              />
            ))}
        </div>
      )}
      <BrowseDialog
        kinds={['modpack']}
        section={browsingPacks ? 'modpack' : null}
        onSectionChange={() => undefined}
        onClose={() => setBrowsingPacks(false)}
        host={null}
        environment="server"
        packAction={m['app.servers.create.submit']()}
        installingPack={
          choose.isPending && typeof choose.variables === 'object'
            ? {
                provider: choose.variables.provider,
                projectId: choose.variables.id,
              }
            : undefined
        }
        onInstallPack={choosePack}
      />
      <CreateDialog pack={pack} open={creating} onOpenChange={setCreating} />
      <ImportDialog open={importing} onOpenChange={setImporting} />
      <DeletedServersDialog open={restoring} onOpenChange={setRestoring} />
      <ConnectDialog open={connecting} onOpenChange={setConnecting} />
      <ServerSettingsDialog />
      <PlayDialog />
      <TaskDialogs />
      <ChangeSoftwareDialog />
      <DuplicateServerDialog />
      <RemoveServerDialog />
    </div>
  );
}

function RemoteSection({
  remote,
  shown,
  isPending,
  error,
  view,
  heading,
}: RemoteServers & {
  shown: Server[] | undefined;
  view: View;
  heading: boolean;
}) {
  const Item = view === 'grid' ? ServerTile : ServerRow;

  return (
    <section className="flex flex-col gap-2">
      {heading && <RemoteHeading remote={remote} />}
      {shown ? (
        shown.length > 0 ? (
          <Collection view={view}>
            {shown.map((server) => (
              <Item key={server.id} server={server} remote={remote} />
            ))}
          </Collection>
        ) : (
          remote.state === 'connected' && (
            <p className="text-xs text-muted-foreground">
              {m['app.servers.none_on_remote']()}
            </p>
          )
        )
      ) : isPending ? (
        <Loading />
      ) : (
        remote.state === 'connected' && <ErrorText error={error} />
      )}
    </section>
  );
}

function Loading() {
  return (
    <Collection view="grid">
      {SKELETON_KEYS.map((key) => (
        <Skeleton key={key} className="aspect-[2/3]" />
      ))}
    </Collection>
  );
}

function softwareFilters(
  servers: Server[],
  names: ReadonlyMap<string, string>,
): Option<string>[] {
  return [...new Set(servers.map(({ software }) => software))]
    .map((id) => ({ value: id, label: names.get(id) ?? id }))
    .sort((a, b) => a.label.localeCompare(b.label));
}
