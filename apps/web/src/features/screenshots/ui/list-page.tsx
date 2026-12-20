import { ImagesIcon, MagnifyingGlassIcon } from '@phosphor-icons/react';
import { useCallback, useMemo, useState } from 'react';

import { EmptyState } from '@/components/empty-state';
import { OptionSelect } from '@/components/option-select';
import { QueryState } from '@/components/query-state';
import { SearchInput } from '@/components/search-input';
import { Skeleton } from '@/components/ui/skeleton';
import { useInstances } from '@/features/instances';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import { GROUP_BY, type GroupBy, groupScreenshots } from '../model/group';
import { useScreenshots } from '../queries/screenshots';
import { Gallery } from './gallery';

export function ScreenshotsPage({
  groupBy,
  onGroupByChange,
}: {
  groupBy: GroupBy;
  onGroupByChange: (groupBy: GroupBy) => void;
}) {
  const screenshots = useScreenshots();
  const instances = useInstances().data;
  const [query, setQuery] = useState('');

  const instanceName = useCallback(
    (id: string) =>
      instances?.find((instance) => instance.id === id)?.name ?? '',
    [instances],
  );
  const groups = useMemo(() => {
    const shown = (screenshots.data ?? []).filter((screenshot) =>
      matchesQuery(
        query,
        screenshot.fileName,
        instanceName(screenshot.instanceId),
      ),
    );
    return shown.length > 0
      ? groupScreenshots(shown, groupBy, instanceName)
      : [];
  }, [screenshots.data, query, groupBy, instanceName]);

  return (
    <QueryState
      query={screenshots}
      pending={<Skeleton className="h-64" />}
      empty={
        <EmptyState
          className="h-full"
          icon={<ImagesIcon />}
          title={m['app.screenshots.empty_title']()}
          description={m['app.screenshots.empty_description']()}
        />
      }
    >
      {() => (
        <div className="flex h-full flex-col gap-4">
          <div className="flex items-center gap-2">
            <SearchInput
              value={query}
              onChange={setQuery}
              placeholder={m['app.screenshots.search']()}
              className="w-64"
            />
            <label
              htmlFor="screenshots-group"
              className="ml-auto text-xs text-muted-foreground"
            >
              {m['app.screenshots.group.label']()}
            </label>
            <OptionSelect
              id="screenshots-group"
              className="w-36"
              options={GROUP_BY.map((value) => ({
                value,
                label: m[`app.screenshots.group.${value}`](),
              }))}
              value={groupBy}
              onChange={onGroupByChange}
            />
          </div>
          {groups.length === 0 ? (
            <EmptyState
              className="flex-1"
              icon={<MagnifyingGlassIcon />}
              title={m['app.screenshots.none_match']()}
            />
          ) : (
            <Gallery groups={groups} instanceName={instanceName} />
          )}
        </div>
      )}
    </QueryState>
  );
}
