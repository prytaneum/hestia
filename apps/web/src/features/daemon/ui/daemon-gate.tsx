import { HardDrivesIcon } from '@phosphor-icons/react';
import { Navigate } from '@tanstack/react-router';
import type { ReactNode } from 'react';

import { EmptyState } from '@/components/empty-state';
import { ErrorText } from '@/components/error-text';
import { QueryState } from '@/components/query-state';
import { Skeleton } from '@/components/ui/skeleton';
import { m } from '@/paraglide/messages.js';

import { hasPaired } from '../model/servers-flag';
import { useRemotes } from '../queries/remotes';
import { useServersFlag } from '../queries/servers-flag';
import { useDaemonStatus, useStartDaemon } from '../queries/status';
import { StartButton } from './start-button';

export function DaemonGate({ children }: { children: ReactNode }) {
  const status = useDaemonStatus();
  const start = useStartDaemon();
  const flag = useServersFlag();
  const paired = hasPaired(useRemotes().data);

  if (flag === false) return <Navigate to="/" replace />;

  return (
    <QueryState query={status} pending={<Skeleton className="h-64" />}>
      {(local) => {
        if (local.state === 'stopped' && !paired) {
          return (
            <EmptyState
              className="h-full"
              icon={<HardDrivesIcon />}
              title={m['app.daemon.gate.stopped_title']()}
              description={m['app.daemon.gate.stopped_description']()}
              action={
                <div className="flex flex-col items-center gap-2">
                  <StartButton
                    pending={start.isPending}
                    onStart={() => start.mutate()}
                  />
                  <ErrorText error={start.error} />
                </div>
              }
            />
          );
        }
        return children;
      }}
    </QueryState>
  );
}
