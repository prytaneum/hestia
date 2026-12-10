import { CloudSlashIcon, WifiSlashIcon } from '@phosphor-icons/react';
import { Link } from '@tanstack/react-router';
import type { ReactNode } from 'react';

import { Empty } from '@/components/empty';
import { buttonVariants } from '@/components/ui/button';
import { cn } from '@/lib/utils';
import { m } from '@/paraglide/messages.js';
import { useNetwork } from '@/queries/net';

export function OfflineState({
  action,
  className,
}: {
  action?: ReactNode;
  className?: string;
}) {
  const network = useNetwork();
  const pinned = network?.offlineMode === true;
  return (
    <Empty
      icon={pinned ? CloudSlashIcon : WifiSlashIcon}
      description={
        pinned ? m['app.network.pinned_body']() : m['app.network.body']()
      }
      action={
        action ?? (
          <Link
            to="/offline"
            className={buttonVariants({ variant: 'outline', size: 'sm' })}
          >
            {m['app.network.details']()}
          </Link>
        )
      }
      className={className}
    >
      {pinned ? m['app.network.pinned_label']() : m['app.network.title']()}
    </Empty>
  );
}

function NetworkLine({ children }: { children: string }) {
  return (
    <p className="flex items-center gap-1.5 text-xs text-muted-foreground">
      <WifiSlashIcon className="size-3.5 shrink-0" />
      {children}
    </p>
  );
}

export function OfflineNotice() {
  return <NetworkLine>{m['app.network.needs_connection']()}</NetworkLine>;
}

export function StaleNotice() {
  return <NetworkLine>{m['app.network.stale']()}</NetworkLine>;
}
