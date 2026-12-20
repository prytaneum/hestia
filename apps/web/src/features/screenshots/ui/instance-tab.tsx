import { ImagesIcon } from '@phosphor-icons/react';
import { useMemo } from 'react';

import type { Instance } from '@/api/instance';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { Skeleton } from '@/components/ui/skeleton';
import { m } from '@/paraglide/messages.js';

import { DEFAULT_GROUP_BY, groupScreenshots } from '../model/group';
import { useScreenshots } from '../queries/screenshots';
import { Gallery } from './gallery';

export function ScreenshotsTab({ instance }: { instance: Instance }) {
  const screenshots = useScreenshots(instance.id);
  const groups = useMemo(
    () =>
      groupScreenshots(
        screenshots.data ?? [],
        DEFAULT_GROUP_BY,
        () => instance.name,
      ),
    [screenshots.data, instance.name],
  );

  return (
    <QueryState
      query={screenshots}
      pending={<Skeleton className="h-40" />}
      empty={
        <EmptyState
          className="flex-1"
          icon={<ImagesIcon />}
          title={m['app.screenshots.empty_title']()}
          description={m['app.screenshots.empty_instance']()}
        />
      }
    >
      {() => <Gallery groups={groups} instanceName={() => instance.name} />}
    </QueryState>
  );
}
