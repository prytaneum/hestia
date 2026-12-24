import { CubeIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { useId } from 'react';

import type { ImportCandidate } from '@/api/instance';
import { ErrorText } from '@/components/error-text';
import { OptionSelect } from '@/components/option-select';
import { Thumbnail } from '@/components/thumbnail';
import { Badge } from '@/components/ui/badge';
import { Checkbox } from '@/components/ui/checkbox';
import { GeneratedThumbnail } from '@/features/icons';
import { m } from '@/paraglide/messages.js';

import {
  isImportable,
  isUnknown,
  isUnsupported,
  type RunsOnChoice,
  runsOn,
} from '../model/imports';
import { useGameVersions, useLoaderName, useLoaders } from '../queries/catalog';

export function ImportRow({
  candidate,
  choice,
  checked,
  duplicate,
  error,
  disabled,
  onCheckedChange,
  onChoice,
}: {
  candidate: ImportCandidate;
  choice: RunsOnChoice | undefined;
  checked: boolean;
  duplicate: boolean;
  error: unknown;
  disabled: boolean;
  onCheckedChange: (checked: boolean) => void;
  onChoice: (choice: RunsOnChoice) => void;
}) {
  const id = useId();
  const importable = isImportable(candidate, choice);
  const unsupported = isUnsupported(candidate);
  const unknown = isUnknown(candidate);
  const loaderName = useLoaderName(
    candidate.loader ?? candidate.loaderName ?? '',
  );
  const meta = unsupported
    ? m['app.instances.import.unsupported']({
        loader: candidate.loaderName ?? '',
      })
    : unknown
      ? m['app.instances.import.runs_on']()
      : `${loaderName} · ${candidate.gameVersion}`;

  return (
    <li
      className={cn(
        'flex items-center gap-3 pr-5',
        importable && !disabled && 'hover:bg-muted/50',
      )}
    >
      <label
        htmlFor={id}
        className={cn(
          'flex min-w-0 flex-1 items-center gap-3 py-2.5 pl-5',
          importable && !disabled ? 'cursor-pointer' : 'cursor-default',
        )}
      >
        <Checkbox
          id={id}
          checked={importable && checked}
          disabled={!importable || disabled}
          aria-label={candidate.name}
          onCheckedChange={onCheckedChange}
        />
        {candidate.icon?.kind === 'generated' ? (
          <GeneratedThumbnail
            icon={candidate.icon}
            className={cn(unsupported && 'opacity-50')}
          />
        ) : (
          <Thumbnail
            icon={CubeIcon}
            src={candidate.icon?.png}
            className={cn(unsupported && 'opacity-50')}
          />
        )}
        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
          <div className="flex min-w-0 items-center gap-2">
            <span
              className={cn(
                'truncate text-sm font-medium',
                unsupported && 'text-muted-foreground',
              )}
            >
              {candidate.name}
            </span>
            {candidate.pack && (
              <Badge variant="secondary">
                {m['app.instances.import.modpack']()}
              </Badge>
            )}
            {duplicate && (
              <Badge variant="outline">
                {m['app.instances.import.duplicate']()}
              </Badge>
            )}
          </div>
          <span
            className={cn(
              'truncate text-xs',
              unsupported ? 'text-warning' : 'text-muted-foreground',
            )}
          >
            {meta}
          </span>
          <ErrorText error={error} />
        </div>
      </label>
      {unknown && (
        <RunsOnFields
          candidate={candidate}
          choice={choice}
          disabled={disabled}
          onChoice={onChoice}
        />
      )}
    </li>
  );
}

function RunsOnFields({
  candidate,
  choice,
  disabled,
  onChoice,
}: {
  candidate: ImportCandidate;
  choice: RunsOnChoice | undefined;
  disabled: boolean;
  onChoice: (choice: RunsOnChoice) => void;
}) {
  const { loader, gameVersion } = runsOn(candidate, choice);
  const loaders = useLoaders().data ?? [];
  const versions = useGameVersions(loader ?? 'vanilla').data ?? [];
  const offered = versions.filter(
    ({ id, kind }) => kind === 'release' || id === candidate.gameVersion,
  );

  return (
    <div className="flex shrink-0 gap-2">
      <OptionSelect
        className="w-28"
        placeholder={m['app.instances.import.loader']()}
        options={loaders.map(({ id, name }) => ({ value: id, label: name }))}
        value={loader}
        disabled={disabled}
        onChange={(next) => onChoice({ ...choice, loader: next })}
      />
      <OptionSelect
        className="w-28"
        placeholder={m['app.instances.import.version']()}
        options={offered.map(({ id }) => ({ value: id, label: id }))}
        value={gameVersion}
        disabled={disabled}
        onChange={(next) => onChoice({ ...choice, gameVersion: next })}
      />
    </div>
  );
}
