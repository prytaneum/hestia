import { useId } from 'react';

import type { Software } from '@/api/server';
import { ErrorText } from '@/components/error-text';
import { Field, FieldLabel } from '@/components/ui/field';
import {
  GameVersionField,
  recommendedLoaderVersion,
  VersionCombobox,
} from '@/features/instances';
import { m } from '@/paraglide/messages.js';

import {
  useSoftwareGameVersions,
  useSoftwareVersions,
} from '../queries/software';

export function VersionFields({
  remote,
  software,
  game,
  softwareVersion,
  onGame,
  onSoftwareVersion,
}: {
  remote: string;
  software: Software;
  game: string;
  softwareVersion: string | null;
  onGame: (version: string) => void;
  onSoftwareVersion: (version: string) => void;
}) {
  const id = useId();
  const games = useSoftwareGameVersions(remote, software.id);
  const versions = useSoftwareVersions(remote, software.id, game);
  const list = versions.data ?? [];
  const recommended = recommendedLoaderVersion(list)?.id;

  return (
    <div className="flex flex-col gap-3">
      <div className="grid grid-cols-2 items-start gap-3">
        <GameVersionField versions={games} value={game} onChange={onGame} />
        {list.length > 0 && (
          <Field>
            <FieldLabel htmlFor={id}>
              {m['app.servers.create.software_version']({
                software: software.name,
              })}
            </FieldLabel>
            <VersionCombobox
              id={id}
              options={list.map((version) => ({
                id: version.id,
                tag:
                  version.id === recommended
                    ? m['app.servers.create.recommended']()
                    : undefined,
              }))}
              value={softwareVersion ?? recommended ?? null}
              onChange={onSoftwareVersion}
            />
          </Field>
        )}
      </div>
      <ErrorText error={versions.error} />
    </div>
  );
}
