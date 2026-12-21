import { Skeleton } from '@/components/ui/skeleton';
import { InstanceSettingsDialog, useInstances } from '@/features/instances';

import { useLibraryState } from '../store';
import { LibraryDock } from './library-dock';
import { LibraryHero } from './library-hero';
import { LibraryQuickPlay } from './library-quick-play';

export function LibraryPage() {
  const query = useInstances();
  const { selected } = useLibraryState();

  if (query.isPending) return <Skeleton className="-m-4 h-[calc(100%+2rem)]" />;

  const instances = query.data ?? [];
  const instance =
    instances.find(({ id }) => id === selected) ?? instances.at(0);

  return (
    <div className="-m-4 flex min-h-[calc(100%+2rem)] flex-col">
      <LibraryHero instance={instance} />
      <LibraryDock instance={instance} instances={instances} />
      <LibraryQuickPlay instances={instances} />
      <InstanceSettingsDialog />
    </div>
  );
}
