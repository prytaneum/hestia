import { WarningIcon, WifiSlashIcon } from '@phosphor-icons/react';

import type { Instance, LaunchWarning } from '@/api/instance';
import { SideCard } from '@/components/detail/side-card';
import { Stat } from '@/components/detail/stat';
import { UsagePanel } from '@/components/metrics/usage-panel';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { formatDate, formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import type { RunningStatus } from '../model/status';
import { syncLabel } from '../model/sync';
import { memoryLimit, USAGE_WINDOW_MS } from '../model/usage';
import { useInstanceFacts } from '../queries/facts';
import { useInstanceUsage } from '../queries/usage';
import type { InstanceTabProps } from '../registry';
import { LogCard } from './detail-logs';
import { ContinueCard } from './detail-overview-continue';
import { InstancePackCard } from './detail-pack-card';

export function OverviewTab({
  instance,
  status,
  busy,
  support,
  play,
}: InstanceTabProps) {
  const facts = useInstanceFacts(instance);
  const lastPlayed = instance.lastPlayedAt
    ? formatRelative(instance.lastPlayedAt)
    : '—';
  const running = status?.state === 'running' ? status : undefined;

  return (
    <div className="grid flex-1 gap-6 lg:grid-cols-[1fr_260px]">
      <div className="flex flex-col gap-4">
        <ContinueCard
          instanceId={instance.id}
          busy={busy}
          support={support}
          play={play}
        />
        <InstanceUsage instance={instance} running={running} />
        {running?.offline && (
          <Alert>
            <WifiSlashIcon />
            <AlertDescription>
              {m['app.instances.status.offline_hint']()}
            </AlertDescription>
          </Alert>
        )}
        {running?.warnings.map((warning) => (
          <Alert key={warningText(warning)}>
            <WarningIcon />
            <AlertDescription>{warningText(warning)}</AlertDescription>
          </Alert>
        ))}
        <LogCard instance={instance} />
      </div>

      <div className="space-y-4">
        <InstancePackCard id={instance.id} busy={busy} />
        <SideCard title={m['app.instances.overview.details']()}>
          <div className="divide-y divide-border">
            <Stat
              label={m['app.instances.overview.loader']()}
              value={facts.loader}
            />
            <Stat
              label={m['app.instances.overview.version']()}
              value={instance.gameVersion}
            />
            <Stat
              label={m['app.instances.overview.java']()}
              value={facts.java ?? m['app.instances.overview.java_auto']()}
            />
            <Stat
              label={m['app.instances.overview.memory']()}
              value={
                facts.memory ?? m['app.instances.overview.memory_default']()
              }
            />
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

function InstanceUsage({
  instance,
  running,
}: {
  instance: Instance;
  running: RunningStatus | undefined;
}) {
  const samples = useInstanceUsage(instance.id).data ?? [];
  return (
    <UsagePanel
      samples={samples}
      span={USAGE_WINDOW_MS}
      memoryLimit={memoryLimit((running ?? instance).memoryMax)}
      live={running !== undefined}
    />
  );
}

function warningText(warning: LaunchWarning) {
  return warning.kind === 'java_mismatch'
    ? m['app.instances.status.java_mismatch']({
        expected: String(warning.expected),
        found: String(warning.found),
      })
    : m['app.instances.status.sync_skipped']({
        kind: syncLabel(warning.sync),
      });
}
