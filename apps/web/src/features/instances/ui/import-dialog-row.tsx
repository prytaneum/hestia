import { CubeIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { useId } from 'react';

import type { ImportCandidate } from '@/api/instance';
import { ErrorText } from '@/components/error-text';
import { Thumbnail } from '@/components/thumbnail';
import { Badge } from '@/components/ui/badge';
import { Checkbox } from '@/components/ui/checkbox';
import { m } from '@/paraglide/messages.js';

import { isImportable } from '../model/imports';
import { useLoaderName } from '../queries/catalog';
import { GeneratedThumbnail } from './instance-icon';

export function ImportRow({
  candidate,
  checked,
  duplicate,
  error,
  disabled,
  onCheckedChange,
}: {
  candidate: ImportCandidate;
  checked: boolean;
  duplicate: boolean;
  error: unknown;
  disabled: boolean;
  onCheckedChange: (checked: boolean) => void;
}) {
  const id = useId();
  const importable = isImportable(candidate);
  const loaderName = useLoaderName(candidate.loader ?? candidate.loaderName);
  const meta = importable
    ? `${loaderName} · ${candidate.gameVersion}`
    : m['app.instances.import.unsupported']({ loader: candidate.loaderName });

  return (
    <li>
      <label
        htmlFor={id}
        className={cn(
          'flex items-center gap-3 px-5 py-2.5',
          importable && !disabled
            ? 'cursor-pointer hover:bg-muted/50'
            : 'cursor-default',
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
            className={cn(!importable && 'opacity-50')}
          />
        ) : (
          <Thumbnail
            icon={CubeIcon}
            src={candidate.icon?.png}
            className={cn(!importable && 'opacity-50')}
          />
        )}
        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
          <div className="flex min-w-0 items-center gap-2">
            <span
              className={cn(
                'truncate text-sm font-medium',
                !importable && 'text-muted-foreground',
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
              importable ? 'text-muted-foreground' : 'text-warning',
            )}
          >
            {meta}
          </span>
          <ErrorText error={error} />
        </div>
      </label>
    </li>
  );
}
