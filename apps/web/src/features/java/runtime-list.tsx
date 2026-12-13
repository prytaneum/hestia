import type { InstallStatus, Release, Runtime } from '@/api/java';
import { ItemGroup } from '@/components/ui/item';

import { groupByMajor } from './group-by-major';
import { MajorGroup } from './major-group';
import { PendingItem } from './pending-item';
import { type Installs, useFindRelease, useJavaUpdates } from './queries';
import { RuntimeItem } from './runtime-item';

type Row =
  | { kind: 'runtime'; major: number; runtime: Runtime }
  | {
      kind: 'pending';
      major: number;
      id: string;
      release: Release;
      status: InstallStatus;
    };

export function RuntimeList({
  runtimes,
  installs,
}: {
  runtimes: Runtime[];
  installs: Installs;
}) {
  const updates = useJavaUpdates().data ?? [];
  const findRelease = useFindRelease();

  const installed = new Set(runtimes.map((runtime) => runtime.id));
  const pending = Object.entries(installs)
    .filter(([id]) => !installed.has(id))
    .map(([id, status]) => ({ id, status, release: findRelease(id) }));

  const rows: Row[] = [
    ...pending.flatMap(({ id, status, release }) =>
      release
        ? [
            {
              kind: 'pending' as const,
              major: release.major,
              id,
              release,
              status,
            },
          ]
        : [],
    ),
    ...runtimes.map((runtime) => ({
      kind: 'runtime' as const,
      major: runtime.major,
      runtime,
    })),
  ];
  const unknown = pending.filter(({ release }) => !release);

  return (
    <div className="flex flex-col gap-5">
      {unknown.length > 0 && (
        <ItemGroup className="gap-2">
          {unknown.map(({ id, status }) => (
            <PendingItem key={id} id={id} status={status} />
          ))}
        </ItemGroup>
      )}
      {groupByMajor(rows, (row) => row.major).map((group) => (
        <MajorGroup key={group.major} major={group.major}>
          {group.items.map((row) =>
            row.kind === 'pending' ? (
              <PendingItem
                key={row.id}
                id={row.id}
                release={row.release}
                status={row.status}
              />
            ) : (
              <RuntimeItem
                key={row.runtime.id}
                runtime={row.runtime}
                update={updates.find(
                  (update) => update.runtime === row.runtime.id,
                )}
                status={installs[row.runtime.id]}
              />
            ),
          )}
        </MajorGroup>
      ))}
    </div>
  );
}
