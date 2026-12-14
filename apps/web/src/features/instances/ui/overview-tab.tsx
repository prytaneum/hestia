import { WarningIcon, WifiSlashIcon } from '@phosphor-icons/react';

import type { Instance, InstanceStatus } from '@/api/instance';
import { SideCard } from '@/components/detail/side-card';
import { Stat } from '@/components/detail/stat';
import { StatCard } from '@/components/detail/stat-card';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { majorLabel, useJavaRuntimes } from '@/features/java';
import { formatDate, formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { loaderLabel } from '../model/loader';

export function OverviewTab({
  instance,
  status,
}: {
  instance: Instance;
  status: InstanceStatus | undefined;
}) {
  const runtimes = useJavaRuntimes().data ?? [];
  const runtime = runtimes.find((item) => item.id === instance.javaRuntime);
  const java = runtime
    ? majorLabel(runtime.major)
    : m['app.instances.overview.java_auto']();
  const memory = instance.memoryMax
    ? m['app.instances.overview.memory_value']({
        size: String(instance.memoryMax),
      })
    : m['app.instances.overview.memory_default']();
  const lastPlayed = instance.lastPlayedAt
    ? formatRelative(instance.lastPlayedAt)
    : '—';
  const running = status?.state === 'running' ? status : undefined;

  return (
    <div className="grid flex-1 gap-6 lg:grid-cols-[1fr_260px]">
      <div className="flex flex-col gap-5">
        <p className="max-w-2xl text-sm leading-relaxed text-foreground/90">
          {m['app.instances.overview.summary']({
            loader: loaderLabel[instance.loader](),
            version: instance.gameVersion,
          })}
        </p>
        <div className="grid grid-cols-3 gap-3">
          <StatCard value={java} label={m['app.instances.overview.java']()} />
          <StatCard
            value={memory}
            label={m['app.instances.overview.memory']()}
          />
          <StatCard
            value={lastPlayed}
            label={m['app.instances.overview.last_played']()}
          />
        </div>
        {running?.offline && (
          <Alert>
            <WifiSlashIcon />
            <AlertDescription>
              {m['app.instances.status.offline_hint']()}
            </AlertDescription>
          </Alert>
        )}
        {running?.warnings.map((warning) => (
          <Alert key={warning.kind}>
            <WarningIcon />
            <AlertDescription>
              {m['app.instances.status.java_mismatch']({
                expected: String(warning.expected),
                found: String(warning.found),
              })}
            </AlertDescription>
          </Alert>
        ))}
      </div>

      <div className="space-y-4">
        <SideCard title={m['app.instances.overview.details']()}>
          <div className="divide-y divide-border">
            <Stat
              label={m['app.instances.overview.loader']()}
              value={loaderLabel[instance.loader]()}
            />
            <Stat
              label={m['app.instances.overview.version']()}
              value={instance.gameVersion}
            />
            <Stat label={m['app.instances.overview.java']()} value={java} />
            <Stat
              label={m['app.instances.overview.created']()}
              value={formatDate(instance.createdAt)}
            />
            <Stat
              label={m['app.instances.overview.last_played']()}
              value={lastPlayed}
            />
          </div>
        </SideCard>
      </div>
    </div>
  );
}
