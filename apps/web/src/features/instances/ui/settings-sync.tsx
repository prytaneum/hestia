import { ArrowsClockwiseIcon } from '@phosphor-icons/react';

import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Skeleton } from '@/components/ui/skeleton';
import { Switch } from '@/components/ui/switch';
import { m } from '@/paraglide/messages.js';

import { syncHint, syncLabel } from '../model/sync';
import { useInstanceSync, useSetInstanceSync } from '../queries/sync';
import type { SettingsSectionProps } from '../registry';

export function SyncSettings({ instance }: SettingsSectionProps) {
  const sync = useInstanceSync(instance.id);
  const set = useSetInstanceSync(instance.id);

  return (
    <SettingsSection
      title={m['app.instances.sync.title']()}
      description={m['app.instances.sync.instance_description']()}
    >
      <QueryState
        query={sync}
        pending={<Skeleton className="h-40" />}
        empty={
          <EmptyState
            icon={<ArrowsClockwiseIcon />}
            title={m['app.instances.sync.nothing_title']()}
            description={m['app.instances.sync.nothing_description']()}
          />
        }
      >
        {(kinds) => (
          <SettingList>
            {kinds.map(({ kind, included }) => (
              <SettingItem
                key={kind}
                htmlFor={`instance-sync-${kind}`}
                label={syncLabel(kind)}
                description={syncHint(kind)}
              >
                <Switch
                  id={`instance-sync-${kind}`}
                  checked={included}
                  disabled={set.isPending}
                  onCheckedChange={(next) =>
                    set.mutate({ kind, included: next })
                  }
                />
              </SettingItem>
            ))}
          </SettingList>
        )}
      </QueryState>
    </SettingsSection>
  );
}
