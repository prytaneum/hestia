import { WarningCircleIcon } from '@phosphor-icons/react';
import type { ReactNode } from 'react';

import type { ServerStatus } from '@/api/server';
import { StateBadge } from '@/components/state-badge';
import { StatusDot } from '@/components/status-dot';
import { m } from '@/paraglide/messages.js';

import { isPreparing, stageLabel } from '../model/status';

function badgeContent(status: ServerStatus): ReactNode {
  if (isPreparing(status)) {
    return (
      <>
        <StatusDot tone="warn" className="animate-pulse" />
        {stageLabel(status)}
      </>
    );
  }
  switch (status.state) {
    case 'running':
      return (
        <>
          <StatusDot tone="on" />
          {m['app.servers.status.running']()}
        </>
      );
    case 'stopping':
      return (
        <>
          <StatusDot tone="warn" className="animate-pulse" />
          {m['app.servers.status.stopping']()}
        </>
      );
    case 'failed':
      return (
        <>
          <WarningCircleIcon />
          {m['app.servers.status.failed']()}
        </>
      );
    default:
      return null;
  }
}

export function StatusBadge({
  status,
  overlay,
}: {
  status: ServerStatus;
  overlay?: boolean;
}) {
  const content = badgeContent(status);
  if (content === null) return null;

  return (
    <StateBadge failed={status.state === 'failed'} overlay={overlay}>
      {content}
    </StateBadge>
  );
}
