import { useQuery } from '@tanstack/react-query';
import { useId, useState } from 'react';
import type { EntryScope } from '@/api';
import { Checkbox } from '@/components/ui/checkbox';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { m } from '@/paraglide/messages.js';
import { instanceQueries } from '@/queries/instance';
import { serverQueries } from '@/queries/server';

type Mode = 'all' | 'none' | 'list';

const MODES = [
  ['all', m['plugin.manager.grant.entries.all']],
  ['none', m['plugin.manager.grant.entries.none']],
  ['list', m['plugin.manager.grant.entries.list']],
] as const;

export function EntryPicker({
  scope,
  onChange,
  disabled = false,
}: {
  scope: EntryScope;
  onChange: (scope: EntryScope) => void;
  disabled?: boolean;
}) {
  const servers = useQuery(serverQueries.list()).data ?? [];
  const instances = useQuery(instanceQueries.list()).data ?? [];
  const [choosing, setChoosing] = useState(scope.ids.length > 0);
  const idPrefix = useId();
  const mode: Mode = choosing
    ? 'list'
    : scope.all
      ? 'all'
      : scope.ids.length > 0
        ? 'list'
        : 'none';
  const groups = [
    [m['plugin.manager.grant.entries.servers'](), servers],
    [m['plugin.manager.grant.entries.instances'](), instances],
  ] as const;

  const pick = (next: Mode) => {
    setChoosing(next === 'list');
    if (next !== 'list') onChange({ all: next === 'all', ids: [] });
  };
  const toggle = (id: string, on: boolean) =>
    onChange({
      all: false,
      ids: on ? [...scope.ids, id] : scope.ids.filter((held) => held !== id),
    });

  return (
    <div className="space-y-2">
      <ToggleGroup
        variant="outline"
        value={[mode]}
        disabled={disabled}
        aria-label={m['plugin.manager.grant.entries.title']()}
        onValueChange={(values: string[]) => {
          const next = values.at(-1) as Mode | undefined;
          if (next && next !== mode) pick(next);
        }}
      >
        {MODES.map(([value, label]) => (
          <ToggleGroupItem key={value} value={value}>
            {label()}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
      {mode === 'list' &&
        (servers.length + instances.length === 0 ? (
          <p className="text-xs text-muted-foreground">
            {m['plugin.manager.grant.entries.empty']()}
          </p>
        ) : (
          <div className="divide-y divide-border border border-border">
            {groups.map(
              ([heading, entries]) =>
                entries.length > 0 && (
                  <fieldset key={heading} className="space-y-1.5 px-3 py-2.5">
                    <legend className="text-[11px] font-medium text-muted-foreground">
                      {heading}
                    </legend>
                    {entries.map((entry) => (
                      <label
                        key={entry.id}
                        htmlFor={`${idPrefix}-${entry.id}`}
                        className="flex items-center gap-2 text-xs"
                      >
                        <Checkbox
                          id={`${idPrefix}-${entry.id}`}
                          checked={scope.ids.includes(entry.id)}
                          disabled={disabled}
                          onCheckedChange={(on) => toggle(entry.id, on)}
                        />
                        {entry.name}
                      </label>
                    ))}
                  </fieldset>
                ),
            )}
          </div>
        ))}
    </div>
  );
}
