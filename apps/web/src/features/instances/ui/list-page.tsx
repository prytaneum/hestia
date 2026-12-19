import { CubeIcon, MagnifyingGlassIcon, PlusIcon } from '@phosphor-icons/react';
import { useMemo, useState } from 'react';

import type { LoaderKind } from '@/api/instance';
import { Collection } from '@/components/collection/collection';
import { FilterMenu } from '@/components/collection/filter-menu';
import type { View } from '@/components/collection/view';
import { ViewToggle } from '@/components/collection/view-toggle';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { SearchInput } from '@/components/search-input';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import { LOADERS, loaderLabel } from '../model/loader';
import { useInstances } from '../queries/instances';
import { useInstanceStatuses } from '../queries/session';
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
  const list = instances.data ?? [];

  const loaders = useMemo(
    () =>
      LOADERS.filter((kind) => list.some((item) => item.loader === kind)).map(
        (kind) => ({ value: kind, label: loaderLabel[kind]() }),
      ),
    [list],
  );
  const shown = useMemo(
    () =>
      list.filter(
        (item) =>
          (!loader || item.loader === loader) &&
          matchesQuery(query, item.name, item.gameVersion),
      ),
    [list, loader, query],
  );

  const newButton = (
    <Button size="sm" onClick={() => setCreating(true)}>
      <PlusIcon data-icon="inline-start" weight="bold" />
      {m['app.instances.new']()}
    </Button>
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
              value={loader}
              onChange={onLoaderChange}
            />
            <ViewToggle view={view} onView={onViewChange} />
            {newButton}
          </div>
        </div>
      )}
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
      <InstanceSettingsDialog />
      <RemoveInstanceDialog />
    </div>
  );
}
