import { cn } from 'cn';
import { useId, useMemo, useState } from 'react';

import type { GameVersion, LoaderKind } from '@/api/instance';
import { ErrorText } from '@/components/error-text';
import { SearchInput } from '@/components/search-input';
import { Badge } from '@/components/ui/badge';
import { Checkbox } from '@/components/ui/checkbox';
import { FieldLabel } from '@/components/ui/field';
import { formatDate } from '@/lib/format';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import { useGameVersions } from '../queries/catalog';

export function VersionList({
  loader,
  value,
  onChange,
}: {
  loader: LoaderKind;
  value: string;
  onChange: (version: string) => void;
}) {
  const versions = useGameVersions(loader);
  const [search, setSearch] = useState('');
  const [showAll, setShowAll] = useState(false);
  const showAllId = useId();

  const list = useMemo(
    () =>
      (versions.data ?? []).filter(
        (version) =>
          (showAll || version.kind === 'release') &&
          matchesQuery(search, version.id),
      ),
    [versions.data, search, showAll],
  );

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3">
      <SearchInput
        value={search}
        onChange={setSearch}
        placeholder={m['app.instances.create.search']()}
      />
      <FieldLabel
        htmlFor={showAllId}
        className="w-fit font-normal text-muted-foreground"
      >
        <Checkbox
          id={showAllId}
          checked={showAll}
          onCheckedChange={(checked) => setShowAll(checked === true)}
        />
        {m['app.instances.create.show_snapshots']()}
      </FieldLabel>
      {versions.isError ? (
        <ErrorText error={versions.error} />
      ) : (
        <div
          role="listbox"
          aria-label={m['app.instances.create.step.version']()}
          className="min-h-0 flex-1 divide-y divide-border overflow-y-auto border border-border"
        >
          {list.length === 0 ? (
            <p className="px-3 py-6 text-center text-xs text-muted-foreground">
              {versions.isPending
                ? m['app.instances.create.loading']()
                : m['app.instances.create.no_versions']()}
            </p>
          ) : (
            list.map((version) => (
              <VersionRow
                key={version.id}
                version={version}
                selected={version.id === value}
                onSelect={() => onChange(version.id)}
              />
            ))
          )}
        </div>
      )}
    </div>
  );
}

function VersionRow({
  version,
  selected,
  onSelect,
}: {
  version: GameVersion;
  selected: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      role="option"
      aria-selected={selected}
      onClick={onSelect}
      className={cn(
        'flex w-full items-center gap-2 px-3 py-2 text-left outline-none transition-colors focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-inset',
        selected ? 'bg-muted text-foreground' : 'hover:bg-muted/50',
      )}
    >
      <span
        className={cn('size-1.5', selected ? 'bg-ember' : 'bg-transparent')}
      />
      <span className="flex-1 font-mono text-xs">{version.id}</span>
      {version.kind === 'snapshot' && (
        <Badge variant="outline">{m['app.instances.create.snapshot']()}</Badge>
      )}
      {version.kind !== 'snapshot' && version.kind !== 'release' && (
        <Badge variant="outline">{m['app.instances.create.old']()}</Badge>
      )}
      <span className="text-[11px] text-muted-foreground tabular-nums">
        {formatDate(version.released)}
      </span>
    </button>
  );
}
