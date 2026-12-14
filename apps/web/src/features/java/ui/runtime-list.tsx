import { DownloadSimpleIcon } from '@phosphor-icons/react';
import type { ReactNode } from 'react';

import type { InstallStatus, Release, Runtime } from '@/api/java';
import { Badge } from '@/components/ui/badge';
import {
  Item,
  ItemContent,
  ItemDescription,
  ItemGroup,
  ItemMedia,
  ItemTitle,
} from '@/components/ui/item';
import { m } from '@/paraglide/messages.js';

import { groupByMajor } from '../model/group-by-major';
import { majorLabel, vendorLabel } from '../model/labels';
import { useFindRelease, useJavaUpdates } from '../queries/catalog';
import { useInstallJava } from '../queries/installs';
import type { Installs } from '../queries/options';
import { InstallFooter } from './install-footer';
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
        <MajorSection key={group.major} major={group.major}>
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
        </MajorSection>
      ))}
    </div>
  );
}

function MajorSection({
  major,
  children,
}: {
  major: number;
  children: ReactNode;
}) {
  const id = `java-major-${major}`;

  return (
    <section aria-labelledby={id} className="flex flex-col gap-2">
      <h3 id={id} className="font-medium text-muted-foreground text-xs">
        {majorLabel(major)}
      </h3>
      <ItemGroup className="gap-2">{children}</ItemGroup>
    </section>
  );
}

function PendingItem({
  id,
  release,
  status,
}: {
  id: string;
  release?: Release;
  status: InstallStatus;
}) {
  const install = useInstallJava();

  return (
    <Item variant="outline" role="listitem">
      <ItemMedia variant="icon">
        <DownloadSimpleIcon />
      </ItemMedia>
      <ItemContent className="min-w-0 gap-0.5">
        <ItemTitle>
          {release
            ? vendorLabel[release.vendor]()
            : m['app.settings.java.pending_title']()}
          {release && (
            <span className="font-mono font-normal text-muted-foreground">
              {release.version}
            </span>
          )}
          {status.state === 'failed' && (
            <Badge variant="destructive">
              {m['app.settings.java.install_failed']()}
            </Badge>
          )}
        </ItemTitle>
        {!release && (
          <ItemDescription className="truncate font-mono">{id}</ItemDescription>
        )}
      </ItemContent>
      <InstallFooter
        id={id}
        status={status}
        label={m['app.settings.java.installing']()}
        onRetry={() => install.mutate(id)}
      />
    </Item>
  );
}
