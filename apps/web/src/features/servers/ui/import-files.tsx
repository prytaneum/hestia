import {
  FileZipIcon,
  FolderOpenIcon,
  WarningIcon,
} from '@phosphor-icons/react';

import { dialogApi } from '@/api/native/dialog';
import { Stat } from '@/components/detail/stat';
import { EmptyState } from '@/components/empty-state';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { kindLabel, kindSingular } from '@/features/content';
import { errorMessage, toAppError } from '@/lib/errors';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { isNoServer } from '../model/errors';
import { ARCHIVE_FILTERS } from '../model/import-form';
import type { ImportPlan } from '../queries/import-plan';

export function FilesStep({
  plan,
  onChoose,
}: {
  plan: ImportPlan;
  onChoose: (path: string | null) => void;
}) {
  const { files, reading, problem, foundSoftware } = plan;
  const title = m['app.servers.import.empty_title']();
  const pick = async (picking: Promise<string | null>) => {
    const path = await picking;
    if (path) onChoose(path);
  };
  const choose = (
    <>
      <Button type="button" onClick={() => pick(dialogApi.pickFolder(title))}>
        <FolderOpenIcon data-icon="inline-start" />
        {m['app.servers.import.choose_folder']()}
      </Button>
      <Button
        type="button"
        variant="outline"
        onClick={() => pick(dialogApi.pickFile(title, ARCHIVE_FILTERS))}
      >
        <FileZipIcon data-icon="inline-start" />
        {m['app.servers.import.choose_zip']()}
      </Button>
    </>
  );

  if (reading) {
    return (
      <div className="grid flex-1 place-items-center">
        <Spinner className="size-5" />
      </div>
    );
  }
  if (problem) {
    const params = toAppError(problem).params;
    return (
      <EmptyState
        className="flex-1"
        icon={<WarningIcon />}
        title={
          isNoServer(problem)
            ? m['app.servers.import.none_title']({ name: params?.name ?? '' })
            : m['app.servers.import.unreadable_title']()
        }
        description={
          isNoServer(problem)
            ? m['app.servers.import.none_description']({
                missing: params?.missing ?? '',
              })
            : errorMessage(problem)
        }
        action={choose}
      />
    );
  }
  if (!files) {
    return (
      <EmptyState
        className="flex-1"
        icon={<FolderOpenIcon />}
        title={title}
        description={m['app.servers.import.empty_description']()}
        action={choose}
      />
    );
  }

  const { found, path, size } = files;
  const { worlds, content, gameVersion } = found;
  const software = found.replaces ?? foundSoftware;
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center gap-2 text-xs">
        <span
          className="min-w-0 flex-1 truncate font-mono text-muted-foreground"
          title={path}
        >
          {path}
        </span>
        <Button
          type="button"
          variant="ghost"
          size="sm"
          onClick={() => onChoose(null)}
        >
          {m['app.servers.import.change']()}
        </Button>
      </div>
      <div className="divide-y divide-border border border-border px-3 py-1">
        <Stat
          label={m['app.servers.overview.software']()}
          value={
            software
              ? [software, found.softwareVersion].filter(Boolean).join(' ')
              : m['app.servers.import.unrecognized']()
          }
        />
        <Stat
          label={m['app.servers.overview.version']()}
          value={gameVersion ?? m['app.servers.import.unrecognized']()}
        />
        {worlds.length > 0 && (
          <Stat
            label={(worlds.length > 1 ? kindLabel : kindSingular).world()}
            value={worlds.join(', ')}
          />
        )}
        {content.map(({ kind, count }) => (
          <Stat key={kind} label={kindLabel[kind]()} value={String(count)} />
        ))}
        <Stat
          label={m['app.servers.import.size']()}
          value={formatBytes(size)}
        />
      </div>
    </div>
  );
}
