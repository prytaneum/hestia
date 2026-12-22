import { useEffect, useMemo, useState } from 'react';

import type { Property } from '@/api/server';
import { ErrorText } from '@/components/error-text';
import { OptionSelect } from '@/components/option-select';
import { QueryState } from '@/components/query-state';
import { SaveButton, SaveStatus } from '@/components/save/save-button';
import { useSaveState } from '@/components/save/use-save-state';
import { SearchInput } from '@/components/search-input';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Skeleton } from '@/components/ui/skeleton';
import { Switch } from '@/components/ui/switch';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import {
  groupLabel,
  PROPERTY_GROUPS,
  type PropertyField,
  propertyFields,
} from '../model/properties';
import { isAlive } from '../model/status';
import { useServerProperties, useSetProperties } from '../queries/properties';
import type { ServerSettingsProps } from '../registry';

type Edits = Record<string, string>;

export function ServerPropertiesSettings(props: ServerSettingsProps) {
  const properties = useServerProperties(props.server);

  return (
    <QueryState query={properties} pending={<Skeleton className="h-64" />}>
      {(list) => <PropertyEditor {...props} properties={list} />}
    </QueryState>
  );
}

function PropertyEditor({
  server,
  onDirtyChange,
  properties,
}: ServerSettingsProps & { properties: Property[] }) {
  const save = useSetProperties(server);
  const { state, run } = useSaveState();
  const [query, setQuery] = useState('');
  const [edits, setEdits] = useState<Edits>({});
  const fields = useMemo(() => propertyFields(properties), [properties]);

  const changes = Object.fromEntries(
    fields
      .filter(({ key, value }) => key in edits && edits[key] !== value)
      .map(({ key }) => [key, edits[key]]),
  );
  const dirty = Object.keys(changes).length > 0;
  const shown = fields.filter(({ key, label }) =>
    matchesQuery(query, key, label),
  );

  useEffect(() => {
    onDirtyChange(dirty);
    return () => onDirtyChange(false);
  }, [dirty, onDirtyChange]);

  const edit = (key: string, value: string) => {
    if (save.isError) save.reset();
    setEdits((prev) => ({ ...prev, [key]: value }));
  };

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        if (!dirty) return;
        void run(async () => {
          await save.mutateAsync(changes);
          setEdits((prev) =>
            Object.fromEntries(
              Object.entries(prev).filter(
                ([key, value]) => changes[key] !== value,
              ),
            ),
          );
        });
      }}
    >
      <SettingsSection
        title={m['app.servers.settings.properties']()}
        description={
          isAlive(server.status)
            ? m['app.servers.settings.restart_to_apply']()
            : m['app.servers.settings.applies_on_start']()
        }
        actions={
          <SearchInput
            value={query}
            onChange={setQuery}
            placeholder={m['app.servers.settings.search_properties']()}
            className="w-56"
          />
        }
      >
        {PROPERTY_GROUPS.map((group) => (
          <PropertyGroupList
            key={group}
            label={groupLabel[group]()}
            fields={shown.filter((field) => field.group === group)}
            edits={edits}
            onEdit={edit}
          />
        ))}
        {shown.length === 0 && (
          <p className="py-6 text-center text-xs text-muted-foreground">
            {m['app.servers.settings.no_properties']()}
          </p>
        )}
        <div className="sticky -bottom-6 -mx-1 -mb-6 flex items-center gap-2 bg-popover px-1 py-4">
          <ErrorText error={save.error} className="min-w-0 flex-1" />
          <SaveStatus state={state} />
          <div className="ml-auto flex shrink-0 items-center gap-2">
            {dirty && (
              <Button
                type="button"
                variant="ghost"
                size="sm"
                disabled={state === 'saving'}
                onClick={() => {
                  save.reset();
                  setEdits({});
                }}
              >
                {m['app.action.discard']()}
              </Button>
            )}
            <SaveButton
              type="submit"
              state={state}
              disabled={!dirty && state === 'idle'}
            />
          </div>
        </div>
      </SettingsSection>
    </form>
  );
}

function PropertyGroupList({
  label,
  fields,
  edits,
  onEdit,
}: {
  label: string;
  fields: PropertyField[];
  edits: Edits;
  onEdit: (key: string, value: string) => void;
}) {
  if (fields.length === 0) return null;

  return (
    <section className="flex flex-col gap-2">
      <h3 className="text-xs font-medium text-muted-foreground">{label}</h3>
      <SettingList>
        {fields.map((field) => (
          <SettingItem
            key={field.key}
            htmlFor={controlId(field.key)}
            label={field.label}
            description={
              field.label !== field.key && (
                <span className="font-mono text-[11px]">{field.key}</span>
              )
            }
          >
            <PropertyInput
              field={field}
              value={edits[field.key] ?? field.value}
              onChange={(value) => onEdit(field.key, value)}
            />
          </SettingItem>
        ))}
      </SettingList>
    </section>
  );
}

const controlId = (key: string) => `property-${key}`;

function PropertyInput({
  field: { key, control },
  value,
  onChange,
}: {
  field: PropertyField;
  value: string;
  onChange: (value: string) => void;
}) {
  const id = controlId(key);

  switch (control.type) {
    case 'toggle':
      return (
        <Switch
          id={id}
          checked={value === 'true'}
          onCheckedChange={(on) => onChange(String(on))}
        />
      );
    case 'select': {
      const options = control.options();
      return (
        <OptionSelect
          id={id}
          options={
            options.some((option) => option.value === value)
              ? options
              : [...options, { value, label: value }]
          }
          value={value}
          onChange={onChange}
          className="w-36"
        />
      );
    }
    default:
      return (
        <Input
          id={id}
          inputMode={control.type === 'number' ? 'numeric' : undefined}
          className={control.type === 'number' ? 'w-24 font-mono' : 'w-64'}
          value={value}
          onChange={(event) => onChange(event.target.value)}
        />
      );
  }
}
