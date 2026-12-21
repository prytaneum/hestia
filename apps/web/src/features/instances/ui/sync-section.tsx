import { SlidersHorizontalIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import type { SyncKind } from '@/api/instance';
import { QueryState } from '@/components/query-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { Switch } from '@/components/ui/switch';
import { m } from '@/paraglide/messages.js';

import { syncHint, syncLabel } from '../model/sync';
import { useDisableSync, useSyncStatus } from '../queries/sync';
import { SyncOptionsDialog } from './sync-options-dialog';
import { SyncSourceDialog } from './sync-source-dialog';

export function SyncSection() {
  const status = useSyncStatus();
  const disable = useDisableSync();
  const [choosing, setChoosing] = useState<SyncKind | null>(null);
  const [editing, setEditing] = useState(false);

  return (
    <FieldGroup>
      <SettingsSection
        title={m['app.instances.sync.title']()}
        description={m['app.instances.sync.description']()}
      >
        <QueryState query={status} pending={<Skeleton className="h-64" />}>
          {(kinds) => (
            <SettingList>
              {kinds.map(({ kind, enabled }) => (
                <SettingItem
                  key={kind}
                  htmlFor={`sync-${kind}`}
                  label={syncLabel(kind)}
                  description={syncHint(kind)}
                >
                  {kind === 'options' && enabled && (
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => setEditing(true)}
                    >
                      <SlidersHorizontalIcon data-icon="inline-start" />
                      {m['app.instances.sync.edit_options']()}
                    </Button>
                  )}
                  <Switch
                    id={`sync-${kind}`}
                    checked={enabled}
                    disabled={disable.isPending}
                    onCheckedChange={(next) =>
                      next ? setChoosing(kind) : disable.mutate(kind)
                    }
                  />
                </SettingItem>
              ))}
            </SettingList>
          )}
        </QueryState>
      </SettingsSection>
      <SyncSourceDialog kind={choosing} onClose={() => setChoosing(null)} />
      <SyncOptionsDialog open={editing} onClose={() => setEditing(false)} />
    </FieldGroup>
  );
}
