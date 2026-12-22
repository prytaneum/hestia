import { useId, useMemo, useState } from 'react';

import type { GameVersion, LoaderKind } from '@/api/instance';
import { ErrorText } from '@/components/error-text';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldLabel } from '@/components/ui/field';
import { formatDate } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { recommendedLoaderVersion } from '../model/loader';
import { latestRelease } from '../model/version';
import {
  useGameVersions,
  useLoader,
  useLoaderVersions,
} from '../queries/catalog';
import { VersionCombobox } from './version-combobox';

interface VersionFieldsProps {
  loader: LoaderKind;
  game: string;
  loaderVersion: string | null;
  onGame: (version: string) => void;
  onLoaderVersion: (version: string) => void;
}

export function VersionFields({
  loader,
  game,
  loaderVersion,
  onGame,
  onLoaderVersion,
}: VersionFieldsProps) {
  const versions = useGameVersions(loader);
  const hasVersions = useLoader(loader)?.hasVersions ?? false;

  return (
    <div className="grid grid-cols-2 items-start gap-3">
      <GameVersionField versions={versions} value={game} onChange={onGame} />
      {hasVersions && (
        <LoaderVersionField
          loader={loader}
          game={game}
          value={loaderVersion}
          onChange={onLoaderVersion}
        />
      )}
    </div>
  );
}

export function GameVersionField({
  versions,
  value,
  onChange,
}: {
  versions: { data: GameVersion[] | undefined; error: unknown };
  value: string;
  onChange: (version: string) => void;
}) {
  const id = useId();
  const [toggled, setToggled] = useState<boolean | null>(null);
  const current = versions.data?.find((version) => version.id === value);
  const showAll =
    toggled ?? (current !== undefined && current.kind !== 'release');

  const options = useMemo(() => {
    const all = versions.data ?? [];
    const latest = latestRelease(all);
    return all
      .filter(
        (version) =>
          showAll || version.kind === 'release' || version.id === value,
      )
      .map((version) => ({
        id: version.id,
        tag: versionTag(version, latest),
        detail: formatDate(version.released),
      }));
  }, [versions.data, showAll, value]);

  return (
    <Field>
      <FieldLabel htmlFor={id}>
        {m['app.instances.create.version']()}
      </FieldLabel>
      <VersionCombobox
        id={id}
        options={options}
        value={value}
        disabled={options.length === 0}
        onChange={onChange}
        footer={
          <FieldLabel
            htmlFor={`${id}-all`}
            className="w-full border-t border-border px-2 py-2.5 font-normal text-muted-foreground"
          >
            <Checkbox
              id={`${id}-all`}
              checked={showAll}
              onCheckedChange={(checked) => setToggled(checked === true)}
            />
            {m['app.instances.create.show_all']()}
          </FieldLabel>
        }
      />
      <ErrorText error={versions.error} />
    </Field>
  );
}

function LoaderVersionField({
  loader,
  game,
  value,
  onChange,
}: {
  loader: LoaderKind;
  game: string;
  value: string | null;
  onChange: (version: string) => void;
}) {
  const id = useId();
  const versions = useLoaderVersions(loader, game);
  const list = versions.data ?? [];
  const recommended = recommendedLoaderVersion(list)?.id;

  return (
    <Field>
      <FieldLabel htmlFor={id}>
        {m['app.instances.loader_version.label']()}
      </FieldLabel>
      <VersionCombobox
        id={id}
        options={list.map((version) => ({
          id: version.id,
          tag:
            version.id === recommended
              ? m['app.instances.loader_version.recommended']()
              : undefined,
        }))}
        value={value ?? recommended ?? null}
        disabled={list.length === 0}
        onChange={onChange}
      />
      <ErrorText error={versions.error} />
    </Field>
  );
}

function versionTag(version: GameVersion, latest: GameVersion | undefined) {
  if (version.id === latest?.id) return m['app.instances.create.latest']();
  if (version.kind === 'release') return undefined;
  return version.kind === 'snapshot'
    ? m['app.instances.create.snapshot']()
    : m['app.instances.create.old']();
}
