import {
  ArrowClockwiseIcon,
  ArrowCounterClockwiseIcon,
  FolderOpenIcon,
  FolderSimpleIcon,
} from '@phosphor-icons/react';
import { useState } from 'react';

import { dialogApi } from '@/api/native/dialog';
import type { RelocateMode, Scheduled, StorageSource } from '@/api/storage';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import {
  Alert,
  AlertAction,
  AlertDescription,
  AlertTitle,
} from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Field,
  FieldDescription,
  FieldGroup,
  FieldLabel,
} from '@/components/ui/field';
import { SidebarMenuBadge } from '@/components/ui/sidebar';
import { m } from '@/paraglide/messages.js';

import { useOpenHome, useRestart, useStorageInfo } from '../queries/info';
import type { RelocateTarget } from '../queries/relocate';
import { PathField } from './path-field';
import { RelocateCard } from './relocate-card';

const sourceLabel: Record<StorageSource, () => string> = {
  default: m['app.storage.source.default'],
  pointer: m['app.storage.source.pointer'],
  env: m['app.storage.source.env'],
};

export function StorageSection() {
  const info = useStorageInfo().data;
  const openHome = useOpenHome();
  const [target, setTarget] = useState<RelocateTarget | null>(null);

  if (!info) return null;
  const locked = info.source === 'env';

  const pickFolder = async () => {
    const path = await dialogApi.pickFolder(
      m['app.storage.picker_title'](),
      info.home,
    );
    if (path) setTarget({ kind: 'change', path });
  };

  return (
    <FieldGroup>
      {info.scheduled && <RestartAlert scheduled={info.scheduled} />}
      <SettingsSection
        title={m['app.settings.storage.legend']()}
        description={m['app.storage.description']()}
      >
        <Field>
          <FieldLabel htmlFor="storage-home">
            {m['app.settings.storage.location']()}
            <Badge variant="outline">{sourceLabel[info.source]()}</Badge>
          </FieldLabel>
          <PathField id="storage-home" path={info.home} />
          {locked && (
            <FieldDescription>{m['app.storage.env_locked']()}</FieldDescription>
          )}
        </Field>
        {target ? (
          <RelocateCard target={target} onClose={() => setTarget(null)} />
        ) : (
          <SettingList>
            <SettingItem
              label={m['app.settings.storage.change_label']()}
              description={m['app.settings.storage.change_hint']()}
            >
              <Button
                variant="outline"
                size="sm"
                disabled={locked}
                onClick={pickFolder}
              >
                <FolderSimpleIcon data-icon="inline-start" />
                {m['app.storage.change']()}
              </Button>
            </SettingItem>
            <SettingItem
              label={m['app.settings.storage.open_label']()}
              description={m['app.settings.storage.open_hint']()}
            >
              <Button
                variant="outline"
                size="sm"
                onClick={() => openHome.mutate()}
              >
                <FolderOpenIcon data-icon="inline-start" />
                {m['app.storage.open']()}
              </Button>
            </SettingItem>
            {info.source === 'pointer' && (
              <SettingItem
                label={m['app.storage.reset']()}
                description={m['app.settings.storage.reset_hint']({
                  path: info.defaultHome,
                })}
              >
                <Button
                  variant="outline"
                  size="sm"
                  onClick={() =>
                    setTarget({ kind: 'reset', path: info.defaultHome })
                  }
                >
                  <ArrowCounterClockwiseIcon data-icon="inline-start" />
                  {m['app.storage.reset']()}
                </Button>
              </SettingItem>
            )}
          </SettingList>
        )}
      </SettingsSection>
    </FieldGroup>
  );
}

export function StorageBadge() {
  const scheduled = useStorageInfo().data?.scheduled;
  if (!scheduled) return null;

  return (
    <SidebarMenuBadge>{m['app.settings.storage.badge']()}</SidebarMenuBadge>
  );
}

const scheduledLabel: Record<RelocateMode, () => string> = {
  switch: m['app.storage.scheduled.switch'],
  move: m['app.storage.scheduled.move'],
};

function RestartAlert({ scheduled }: { scheduled: Scheduled }) {
  const restart = useRestart();

  return (
    <Alert>
      <ArrowClockwiseIcon />
      <AlertTitle>{m['app.settings.storage.restart_title']()}</AlertTitle>
      <AlertDescription>
        <p>{scheduledLabel[scheduled.mode]()}</p>
        <p className="truncate font-mono" title={scheduled.to}>
          {scheduled.to}
        </p>
      </AlertDescription>
      <AlertAction>
        <Button
          size="xs"
          disabled={restart.isPending}
          onClick={() => restart.mutate()}
        >
          {m['app.storage.scheduled.restart']()}
        </Button>
      </AlertAction>
    </Alert>
  );
}
