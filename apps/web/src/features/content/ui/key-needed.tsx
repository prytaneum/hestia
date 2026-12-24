import { KeyIcon } from '@phosphor-icons/react';

import type { ProviderInfo } from '@/api/content';
import { EmptyState } from '@/components/empty-state';
import { Button } from '@/components/ui/button';
import { remoteLabel } from '@/features/daemon';
import { m } from '@/paraglide/messages.js';

import { useKeyHolder } from '../queries/providers';
import { keyStore } from '../store';

interface KeyNeededProps {
  catalog: string | null;
  provider: ProviderInfo;
}

export function KeyNeeded({ catalog, provider }: KeyNeededProps) {
  const remote = useKeyHolder(catalog);
  return (
    <EmptyState
      icon={<KeyIcon />}
      title={
        remote
          ? m['app.content.key.needed_remote']({
              remote: remoteLabel(remote),
              provider: provider.name,
            })
          : m['app.content.key.needed']({ provider: provider.name })
      }
      description={
        remote
          ? m['app.content.key.needed_remote_hint']()
          : m['app.content.key.needed_hint']({ provider: provider.name })
      }
      action={
        <Button
          size="sm"
          onClick={() => keyStore.actions.open({ provider, remote })}
        >
          {m['app.content.key.add']()}
        </Button>
      }
    />
  );
}

export function KeyNotice({ catalog, provider }: KeyNeededProps) {
  const remote = useKeyHolder(catalog);
  return (
    <div className="flex items-center justify-between gap-4 text-xs text-muted-foreground">
      <span>
        {m['app.content.key.needed_download']({
          remote: remote
            ? remoteLabel(remote)
            : m['app.content.key.this_computer'](),
          provider: provider.name,
        })}
      </span>
      <Button
        type="button"
        variant="outline"
        size="sm"
        onClick={() => keyStore.actions.open({ provider, remote })}
      >
        {m['app.content.key.add']()}
      </Button>
    </div>
  );
}
