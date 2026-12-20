import { CaretDownIcon, CheckIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import {
  CHANNELS,
  type Channel,
  type ContentFile,
  type Folder,
  type Project,
  type Target,
} from '@/api/content';
import type { Instance } from '@/api/instance';
import { ErrorText } from '@/components/error-text';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Spinner } from '@/components/ui/spinner';
import { formatDate } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { gameSummary } from '../model/filters';
import { useVersions } from '../queries/browse';
import { useInstallContent } from '../queries/files';

const channelLabel: Record<Channel, () => string> = {
  release: m['app.content.channel.release'],
  beta: m['app.content.channel.beta'],
  alpha: m['app.content.channel.alpha'],
};

export function InstallAction({
  project,
  folder,
  instance,
  target,
  installed,
}: {
  project: Project;
  folder: Folder;
  instance: Instance;
  target: Target;
  installed: ContentFile | undefined;
}) {
  const [open, setOpen] = useState(false);
  const install = useInstallContent(instance.id, folder);
  const missing = install.data?.missing ?? [];

  return (
    <div className="flex shrink-0 flex-col items-end gap-1">
      <div className="flex">
        <Button
          size="sm"
          disabled={install.isPending || installed !== undefined}
          onClick={() =>
            install.mutate({
              request: { provider: project.provider, projectId: project.id },
              title: project.title,
            })
          }
        >
          {install.isPending && <Spinner data-icon="inline-start" />}
          {installed && <CheckIcon data-icon="inline-start" />}
          {installed
            ? m['app.content.installed']()
            : m['app.content.install']()}
        </Button>
        <DropdownMenu open={open} onOpenChange={setOpen}>
          <DropdownMenuTrigger
            render={
              <Button
                variant="outline"
                size="icon-sm"
                aria-label={m['app.content.versions']()}
                title={m['app.content.versions']()}
                disabled={install.isPending}
              />
            }
          >
            <CaretDownIcon />
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" className="max-h-80 w-72">
            {open && (
              <VersionMenu
                project={project}
                folder={folder}
                target={target}
                installedVersion={installed?.source?.versionId}
                onSelect={(versionId) =>
                  install.mutate({
                    request: {
                      provider: project.provider,
                      projectId: project.id,
                      versionId,
                    },
                    title: project.title,
                  })
                }
              />
            )}
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
      {missing.length > 0 && (
        <p className="max-w-56 text-right text-xs text-warning">
          {m['app.content.missing']({ names: missing.join(', ') })}
        </p>
      )}
      <ErrorText error={install.error} className="max-w-56 text-right" />
    </div>
  );
}

function VersionMenu({
  project,
  folder,
  target,
  installedVersion,
  onSelect,
}: {
  project: Project;
  folder: Folder;
  target: Target;
  installedVersion: string | undefined;
  onSelect: (versionId: string) => void;
}) {
  const [channels, setChannels] = useState<Channel[]>([...CHANNELS]);
  const versions = useVersions(
    project.provider,
    project.id,
    folder.kind,
    target,
    true,
  );
  const shown = (versions.data ?? []).filter((version) =>
    channels.includes(version.channel),
  );

  return (
    <>
      <DropdownMenuGroup>
        <DropdownMenuLabel>
          {m['app.content.version_channels']()}
        </DropdownMenuLabel>
        {CHANNELS.map((channel) => (
          <DropdownMenuCheckboxItem
            key={channel}
            checked={channels.includes(channel)}
            onCheckedChange={(checked) =>
              setChannels((current) =>
                checked
                  ? [...current, channel]
                  : current.filter((item) => item !== channel),
              )
            }
          >
            {channelLabel[channel]()}
          </DropdownMenuCheckboxItem>
        ))}
      </DropdownMenuGroup>
      <DropdownMenuSeparator />
      <DropdownMenuGroup>
        {versions.isPending ? (
          <DropdownMenuItem disabled>
            <Spinner />
          </DropdownMenuItem>
        ) : shown.length === 0 ? (
          <>
            <DropdownMenuItem disabled>
              {m['app.content.no_versions']()}
            </DropdownMenuItem>
            <ErrorText error={versions.error} className="px-2 pb-1" />
          </>
        ) : (
          shown.map((version) => (
            <DropdownMenuItem
              key={version.id}
              onClick={() => onSelect(version.id)}
              className="items-start"
            >
              <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                <div className="flex items-center gap-2">
                  <span className="truncate font-medium">{version.number}</span>
                  {version.id === installedVersion && (
                    <CheckIcon className="text-ember" />
                  )}
                </div>
                <span className="truncate text-[11px] text-muted-foreground">
                  {m['app.content.version_meta']({
                    games: gameSummary(version.gameVersions),
                    date: formatDate(version.published),
                  })}
                </span>
              </div>
              {version.channel !== 'release' && (
                <Badge variant="outline">
                  {channelLabel[version.channel]()}
                </Badge>
              )}
            </DropdownMenuItem>
          ))
        )}
      </DropdownMenuGroup>
    </>
  );
}
