import {
  ArrowSquareInIcon,
  CompassIcon,
  CubeIcon,
  MagnifyingGlassIcon,
  PackageIcon,
  PlusIcon,
} from '@phosphor-icons/react';
import { useNavigate } from '@tanstack/react-router';
import { useMemo, useState } from 'react';

import { dialogApi } from '@/api/dialog';
import type { LoaderKind } from '@/api/instance';
import { Collection } from '@/components/collection/collection';
import { FilterMenu } from '@/components/collection/filter-menu';
import type { View } from '@/components/collection/view';
import { ViewToggle } from '@/components/collection/view-toggle';
import { EmptyState } from '@/components/empty-state';
import { ErrorText } from '@/components/error-text';
import { QueryState } from '@/components/query-state';
import { SearchInput } from '@/components/search-input';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { BrowseDialog } from '@/features/content';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import { IMPORT_FILTERS } from '../model/imports';
import { useLoaders } from '../queries/catalog';
import { useInstances } from '../queries/instances';
import { useImportPack, useInstallPack } from '../queries/packs';
import { useInstanceStatuses } from '../queries/session';
import { ExportDialog } from './export-dialog';
import { ImportDialog } from './import-dialog';
import { RemoveInstanceDialog } from './instance-actions';
import { InstanceTile } from './list-tile';
import { InstanceSettingsDialog } from './settings-dialog';
import { CreateDialog } from './version-create-dialog';

const SKELETON_KEYS = Array.from(
  { length: 8 },
  (_, index) => `skeleton-${index}`,
);

export function InstancesPage({
  view,
  loader,
  onViewChange,
  onLoaderChange,
}: {
  view: View;
  loader: LoaderKind | undefined;
  onViewChange: (view: View) => void;
  onLoaderChange: (loader: LoaderKind | undefined) => void;
}) {
  const instances = useInstances();
  const statuses = useInstanceStatuses();
  const [query, setQuery] = useState('');
  const [creating, setCreating] = useState(false);
  const [importing, setImporting] = useState(false);
  const importPack = useImportPack();
  const installPack = useInstallPack();
  const [browsingPacks, setBrowsingPacks] = useState(false);
  const navigate = useNavigate();
  const list = instances.data ?? [];
  const registry = useLoaders().data;
  const active = registry?.some((info) => info.id === loader)
    ? loader
    : undefined;

  const pickPack = async () => {
    const path = await dialogApi.pickFile(
      m['app.instances.pack.import_picker_title'](),
      IMPORT_FILTERS,
    );
    if (!path) return;
    importPack.mutate(path, {
      onSuccess: (instance) =>
        navigate({
          to: '/instances/$instanceId',
          params: { instanceId: instance.id },
        }),
    });
  };

  const loaders = useMemo(
    () =>
      (registry ?? [])
        .filter((info) => list.some((item) => item.loader === info.id))
        .map((info) => ({ value: info.id, label: info.name })),
    [registry, list],
  );
  const shown = useMemo(
    () =>
      list.filter(
        (item) =>
          (!active || item.loader === active) &&
          matchesQuery(query, item.name, item.gameVersion),
      ),
    [list, active, query],
  );

  const newButton = (
    <>
      <Button
        variant="outline"
        size="sm"
        onClick={() => setBrowsingPacks(true)}
      >
        <CompassIcon data-icon="inline-start" />
        {m['app.content.browse_modpacks']()}
      </Button>
      <Button
        variant="outline"
        size="sm"
        disabled={importPack.isPending}
        onClick={pickPack}
      >
        <PackageIcon data-icon="inline-start" />
        {m['app.instances.pack.import']()}
      </Button>
      <Button variant="outline" size="sm" onClick={() => setImporting(true)}>
        <ArrowSquareInIcon data-icon="inline-start" />
        {m['app.instances.import.open']()}
      </Button>
      <Button size="sm" onClick={() => setCreating(true)}>
        <PlusIcon data-icon="inline-start" weight="bold" />
        {m['app.instances.new']()}
      </Button>
    </>
  );

  return (
    <div className="flex min-h-full flex-col gap-4">
      {list.length > 0 && (
        <div className="flex items-center gap-2">
          <SearchInput
            value={query}
            onChange={setQuery}
            placeholder={m['app.instances.search']()}
            className="w-64"
          />
          <div className="ml-auto flex items-center gap-2">
            <FilterMenu
              title={m['app.instances.filter.loader']()}
              options={loaders}
              value={active}
              onChange={onLoaderChange}
            />
            <ViewToggle view={view} onView={onViewChange} />
            {newButton}
          </div>
        </div>
      )}
      <ErrorText error={importPack.error ?? installPack.error} />
      <BrowseDialog
        kinds={['modpack']}
        section={browsingPacks ? 'modpack' : null}
        onSectionChange={() => undefined}
        onClose={() => setBrowsingPacks(false)}
        instance={null}
        installingPack={
          installPack.isPending ? installPack.variables : undefined
        }
        onInstallPack={(project) =>
          installPack.mutate(
            { provider: project.provider, projectId: project.id },
            {
              onSuccess: (instance) => {
                setBrowsingPacks(false);
                navigate({
                  to: '/instances/$instanceId',
                  params: { instanceId: instance.id },
                });
              },
            },
          )
        }
      />
      <QueryState
        query={instances}
        pending={
          <Collection view="grid">
            {SKELETON_KEYS.map((key) => (
              <Skeleton key={key} className="aspect-[2/3]" />
            ))}
          </Collection>
        }
        empty={
          <EmptyState
            className="flex-1"
            icon={<CubeIcon />}
            title={m['app.instances.empty_title']()}
            description={m['app.instances.empty_description']()}
            action={newButton}
          />
        }
      >
        {() =>
          shown.length === 0 ? (
            <EmptyState
              icon={<MagnifyingGlassIcon />}
              title={m['app.instances.none_match']()}
            />
          ) : (
            <Collection view={view}>
              {shown.map((instance) => (
                <InstanceTile
                  key={instance.id}
                  instance={instance}
                  status={statuses[instance.id]}
                  view={view}
                />
              ))}
            </Collection>
          )
        }
      </QueryState>
      <CreateDialog open={creating} onOpenChange={setCreating} />
      <ImportDialog open={importing} onOpenChange={setImporting} />
      <InstanceSettingsDialog />
      <ExportDialog />
      <RemoveInstanceDialog />
    </div>
  );
}
