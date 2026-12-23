import { PlugsIcon } from '@phosphor-icons/react';

import type { Remote } from '@/api/daemon';
import { EmptyState } from '@/components/empty-state';
import { linkLabel } from '@/features/daemon';

export function RemoteOffline({ remote }: { remote: Remote }) {
  return (
    <EmptyState
      className="flex-1"
      icon={<PlugsIcon />}
      description={linkLabel(remote)}
    />
  );
}
