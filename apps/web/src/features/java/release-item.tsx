import { CheckIcon, DownloadSimpleIcon } from '@phosphor-icons/react';

import type { InstallStatus, Release } from '@/api/java';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemTitle,
} from '@/components/ui/item';
import { m } from '@/paraglide/messages.js';

import { InstallFooter } from './install-footer';
import { vendorLabel } from './labels';
import { useInstallJava } from './queries';

export function ReleaseItem({
  release,
  recommended,
  installed,
  status,
}: {
  release: Release;
  recommended: boolean;
  installed: boolean;
  status?: InstallStatus;
}) {
  const install = useInstallJava();
  const busy = status?.state === 'running' || install.isPending;

  return (
    <Item variant="outline" size="sm" role="listitem">
      <ItemContent className="min-w-0">
        <ItemTitle>
          {vendorLabel[release.vendor]()}
          <span className="font-mono font-normal text-muted-foreground">
            {release.version}
          </span>
          {recommended && (
            <Badge variant="secondary">
              {m['app.settings.java.recommended']()}
            </Badge>
          )}
        </ItemTitle>
      </ItemContent>
      <ItemActions>
        {installed ? (
          <span className="flex items-center gap-1 text-muted-foreground">
            <CheckIcon className="size-3.5" />
            {m['app.settings.java.installed']()}
          </span>
        ) : (
          status?.state !== 'running' && (
            <Button
              variant={recommended ? 'default' : 'outline'}
              size="sm"
              disabled={busy}
              onClick={() => install.mutate(release.id)}
            >
              <DownloadSimpleIcon data-icon="inline-start" />
              {m['app.settings.java.install_action']()}
            </Button>
          )
        )}
      </ItemActions>
      <InstallFooter
        id={release.id}
        status={status}
        label={m['app.settings.java.installing']()}
        onRetry={() => install.mutate(release.id)}
      />
    </Item>
  );
}
