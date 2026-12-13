import { DownloadSimpleIcon } from '@phosphor-icons/react';

import type { InstallStatus, Release } from '@/api/java';
import { Badge } from '@/components/ui/badge';
import {
  Item,
  ItemContent,
  ItemDescription,
  ItemMedia,
  ItemTitle,
} from '@/components/ui/item';
import { m } from '@/paraglide/messages.js';

import { InstallFooter } from './install-footer';
import { vendorLabel } from './labels';
import { useInstallJava } from './queries';

export function PendingItem({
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
