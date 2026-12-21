import { HardDrivesIcon } from '@phosphor-icons/react';

import { EmptyState } from '@/components/empty-state';
import { DaemonGate } from '@/features/daemon';
import { m } from '@/paraglide/messages.js';

export function ServersPage() {
  return (
    <DaemonGate>
      <EmptyState
        className="h-full"
        icon={<HardDrivesIcon />}
        title={m['app.servers.empty_title']()}
        description={m['app.servers.empty_description']()}
      />
    </DaemonGate>
  );
}
