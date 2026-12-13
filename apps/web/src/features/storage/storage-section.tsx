import {
  ArrowCounterClockwiseIcon,
  FolderOpenIcon,
  FolderSimpleIcon,
} from '@phosphor-icons/react';
import { open } from '@tauri-apps/plugin-dialog';
import { useState } from 'react';

import type { StorageSource } from '@/api/storage';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Field,
  FieldDescription,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from '@/components/ui/field';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemGroup,
  ItemTitle,
} from '@/components/ui/item';
import { m } from '@/paraglide/messages.js';

import { PathField } from './path-field';
import { type RelocateTarget, useOpenHome, useStorageInfo } from './queries';
import { RelocateCard } from './relocate-card';
import { RestartAlert } from './restart-alert';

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
    const path = await open({
      directory: true,
      title: m['app.storage.picker_title'](),
      defaultPath: info.home,
    });
    if (typeof path === 'string') setTarget({ kind: 'change', path });
  };

  return (
    <FieldGroup>
      {info.scheduled && <RestartAlert scheduled={info.scheduled} />}
      <FieldSet>
        <FieldLegend>{m['app.settings.storage.legend']()}</FieldLegend>
        <FieldDescription>{m['app.storage.description']()}</FieldDescription>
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
          <ItemGroup className="gap-2">
            <Item variant="outline" role="listitem">
              <ItemContent>
                <ItemTitle>
                  {m['app.settings.storage.change_label']()}
                </ItemTitle>
                <ItemDescription>
                  {m['app.settings.storage.change_hint']()}
                </ItemDescription>
              </ItemContent>
              <ItemActions>
                <Button
                  variant="outline"
                  size="sm"
                  disabled={locked}
                  onClick={pickFolder}
                >
                  <FolderSimpleIcon data-icon="inline-start" />
                  {m['app.storage.change']()}
                </Button>
              </ItemActions>
            </Item>
            <Item variant="outline" role="listitem">
              <ItemContent>
                <ItemTitle>{m['app.settings.storage.open_label']()}</ItemTitle>
                <ItemDescription>
                  {m['app.settings.storage.open_hint']()}
                </ItemDescription>
              </ItemContent>
              <ItemActions>
                <Button
                  variant="outline"
                  size="sm"
                  onClick={() => openHome.mutate()}
                >
                  <FolderOpenIcon data-icon="inline-start" />
                  {m['app.storage.open']()}
                </Button>
              </ItemActions>
            </Item>
            {info.source === 'pointer' && (
              <Item variant="outline" role="listitem">
                <ItemContent>
                  <ItemTitle>{m['app.storage.reset']()}</ItemTitle>
                  <ItemDescription>
                    {m['app.settings.storage.reset_hint']({
                      path: info.defaultHome,
                    })}
                  </ItemDescription>
                </ItemContent>
                <ItemActions>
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
                </ItemActions>
              </Item>
            )}
          </ItemGroup>
        )}
      </FieldSet>
    </FieldGroup>
  );
}
