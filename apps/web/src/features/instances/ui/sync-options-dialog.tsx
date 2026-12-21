import {
  ChatTextIcon,
  GearSixIcon,
  type Icon,
  KeyboardIcon,
  MagnifyingGlassIcon,
  MonitorIcon,
  MouseIcon,
  PersonArmsSpreadIcon,
  PuzzlePieceIcon,
  SpeakerHighIcon,
} from '@phosphor-icons/react';
import { useMemo, useState } from 'react';

import type { SharedOption } from '@/api/instance';
import { EmptyState } from '@/components/empty-state';
import { SearchInput } from '@/components/search-input';
import { SidebarDialog } from '@/components/sidebar-dialog';
import { Switch } from '@/components/ui/switch';
import { VirtualList } from '@/components/virtual-list';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import {
  type GameOption,
  gameOption,
  OPTION_CATEGORIES,
  type OptionCategory,
} from '../model/game-options';
import { useEditSharedOption, useSharedOptions } from '../queries/sync';
import { OptionField } from './sync-options-field';

const ICONS: Record<OptionCategory, Icon> = {
  video: MonitorIcon,
  sound: SpeakerHighIcon,
  controls: MouseIcon,
  keys: KeyboardIcon,
  chat: ChatTextIcon,
  accessibility: PersonArmsSpreadIcon,
  general: GearSixIcon,
  other: PuzzlePieceIcon,
};

const ROW_ESTIMATE = 45;

interface Row extends GameOption {
  shared: SharedOption;
}

export function SyncOptionsDialog({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const options = useSharedOptions().data;
  const [category, setCategory] = useState<OptionCategory>('video');
  const [query, setQuery] = useState('');

  const rows = useMemo(
    () =>
      (options ?? [])
        .map(
          (shared): Row => ({
            ...gameOption(shared.key, shared.value),
            shared,
          }),
        )
        .sort((a, b) => a.order - b.order || a.label.localeCompare(b.label)),
    [options],
  );
  const categories = OPTION_CATEGORIES.filter((id) =>
    rows.some((row) => row.category === id),
  ).map((id) => ({
    id,
    label: m[`app.instances.sync.category.${id}`],
    icon: ICONS[id],
  }));

  if (categories.length === 0) return null;

  return (
    <SidebarDialog
      open={open}
      onClose={onClose}
      title={m['app.instances.sync.options_title']()}
      description={m['app.instances.sync.options_description']()}
      root={m['app.instances.sync.options_title']()}
      items={categories}
      active={category}
      onSelect={(next) => {
        setCategory(next);
        setQuery('');
      }}
      scroll={false}
    >
      {(current) => {
        const shown = rows.filter((row) =>
          query.trim()
            ? matchesQuery(query, row.label, row.key)
            : row.category === current.id,
        );
        return (
          <div className="flex min-h-0 flex-1 flex-col gap-3">
            <div className="flex items-center gap-3">
              <SearchInput
                value={query}
                onChange={setQuery}
                placeholder={m['app.instances.sync.search']()}
                className="w-64"
              />
              <span className="ml-auto text-xs text-muted-foreground">
                {m['app.instances.sync.synced_column']()}
              </span>
            </div>
            {shown.length === 0 ? (
              <EmptyState
                className="flex-1"
                icon={<MagnifyingGlassIcon />}
                title={m['app.instances.sync.none_match']()}
              />
            ) : (
              <VirtualList
                key={query.trim() ? 'search' : current.id}
                items={shown}
                getKey={(row) => row.key}
                estimateSize={ROW_ESTIMATE}
                renderItem={(row) => <OptionRow row={row} />}
              />
            )}
          </div>
        );
      }}
    </SidebarDialog>
  );
}

function OptionRow({ row }: { row: Row }) {
  const edit = useEditSharedOption();
  const { key, shared, label, control } = row;
  const fieldId = `sync-option-${key}`;

  return (
    <div className="flex min-h-11 items-center gap-3 px-3 py-1.5 text-xs">
      <label htmlFor={fieldId} className="min-w-0 flex-1 truncate" title={key}>
        {label}
      </label>
      <OptionField
        id={fieldId}
        control={control}
        value={shared.value}
        disabled={!shared.synced}
        onChange={(value) => edit.mutate({ key, value })}
      />
      <Switch
        size="sm"
        aria-label={m['app.instances.sync.sync_option']({ name: label })}
        checked={shared.synced}
        onCheckedChange={(synced) => edit.mutate({ key, synced })}
      />
    </div>
  );
}
