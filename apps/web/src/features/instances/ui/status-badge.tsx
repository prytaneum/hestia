import { WarningCircleIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import type { ReactNode } from 'react';

import type { InstanceStatus } from '@/api/instance';
import { StatusDot } from '@/components/status-dot';
import { Badge } from '@/components/ui/badge';
import { m } from '@/paraglide/messages.js';

import { isPreparing, stageLabel } from '../model/status';

function badgeContent(status: InstanceStatus | undefined): ReactNode {
  if (status?.state === 'running') {
    return (
      <>
        <StatusDot tone="on" />
        {m['app.instances.status.running']()}
        {status.offline && (
          <span className="text-muted-foreground">
            · {m['app.instances.status.offline']()}
          </span>
        )}
      </>
    );
  }
  if (isPreparing(status)) {
    return (
      <>
        <StatusDot tone="warn" className="animate-pulse" />
        {stageLabel(status)}
      </>
    );
  }
  if (status?.state === 'failed') {
    return (
      <>
        <WarningCircleIcon />
        {m['app.instances.status.failed']()}
      </>
    );
  }
  return null;
}

export function StatusBadge({
  status,
  overlay,
}: {
  status: InstanceStatus | undefined;
  overlay?: boolean;
}) {
  const content = badgeContent(status);
  if (content === null) return null;

  return (
    <Badge
      variant={status?.state === 'failed' ? 'destructive' : 'secondary'}
      className={cn(
        'gap-1.5',
        overlay && 'bg-background/80 backdrop-blur-xs dark:bg-background/80',
      )}
    >
      {content}
    </Badge>
  );
}
