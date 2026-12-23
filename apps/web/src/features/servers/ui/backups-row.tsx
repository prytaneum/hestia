import {
  ArchiveIcon,
  CaretRightIcon,
  DownloadSimpleIcon,
  HardDrivesIcon,
  TrashIcon,
  WarningCircleIcon,
} from '@phosphor-icons/react';
import { cn } from 'cn';
import { type ReactNode, useState } from 'react';

import { dialogApi } from '@/api/native/dialog';
import type { Backup } from '@/api/server';
import type { Action } from '@/components/action-items';
import { ActionMenu } from '@/components/action-menu';
import { Stat } from '@/components/detail/stat';
import { Thumbnail } from '@/components/thumbnail';
import { Badge } from '@/components/ui/badge';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemFooter,
  ItemTitle,
} from '@/components/ui/item';
import { Spinner } from '@/components/ui/spinner';
import { errorMessage } from '@/lib/errors';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import {
  type BackupTarget,
  backupFileName,
  backupTitle,
  type FinishedBackup,
  isFinished,
  kindLabel,
} from '../model/backups';
import { fileName } from '../model/files';
import { useDownloadBackup } from '../queries/backups';
import { useSoftwareName } from '../queries/software';
import { backupStore } from '../store';

const ZIP = [{ name: 'Zip', extensions: ['zip'] }];

interface BackupRowProps<B extends Backup> {
  remote: string;
  backup: B;
  title?: string;
  busy?: boolean;
  children?: ReactNode;
}

export function BackupRow({ backup, ...props }: BackupRowProps<Backup>) {
  if (isFinished(backup)) return <FinishedRow backup={backup} {...props} />;
  const { remote } = props;
  const failed = backup.state === 'failed';
  const text = failed
    ? m['app.servers.backups.failed']({ reason: errorMessage(backup.error) })
    : m['app.servers.backups.running']();

  return (
    <Item size="sm">
      <Thumbnail
        icon={failed ? WarningCircleIcon : ArchiveIcon}
        className={cn(failed && 'text-destructive')}
      />
      <ItemContent className="min-w-0">
        <ItemTitle>
          {backupTitle(backup)}
          <KindBadge backup={backup} />
        </ItemTitle>
        <ItemDescription
          className={cn('line-clamp-1', failed && 'text-destructive')}
          title={failed ? backup.error.detail : undefined}
        >
          {text}
        </ItemDescription>
      </ItemContent>
      {failed ? (
        <ActionMenu actions={[removeAction({ remote, backup })]} />
      ) : (
        <Spinner className="text-muted-foreground" />
      )}
    </Item>
  );
}

function FinishedRow({
  remote,
  backup,
  title,
  busy,
  children,
}: BackupRowProps<FinishedBackup>) {
  const [open, setOpen] = useState(false);
  const download = useDownloadBackup();
  const software = useSoftwareName({ remote, software: backup.software });
  const target = { remote, backup };

  const save = async () => {
    const path = await dialogApi.saveFile(
      m['app.servers.backups.download_title'](),
      `${fileName(backupFileName(backup))}.zip`,
      ZIP,
    );
    if (path) download.mutate({ target, path });
  };
  return (
    <Item size="sm">
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
        className="flex min-w-0 flex-1 items-center gap-2.5 text-left"
      >
        <Thumbnail icon={ArchiveIcon} />
        <ItemContent className="min-w-0">
          <ItemTitle>
            {title ?? backupTitle(backup)}
            <KindBadge backup={backup} />
            <CaretRightIcon
              className={cn(
                'size-3 text-muted-foreground transition-transform',
                open && 'rotate-90',
              )}
            />
          </ItemTitle>
          <ItemDescription className="line-clamp-1">
            {[
              title && backupTitle(backup),
              formatBytes(backup.size),
              [software, backup.softwareVersion].filter(Boolean).join(' '),
              backup.gameVersion,
            ]
              .filter(Boolean)
              .join(' · ')}
          </ItemDescription>
        </ItemContent>
      </button>
      <ItemActions>
        {(download.isPending || busy) && (
          <Spinner className="text-muted-foreground" />
        )}
        {children}
        <ActionMenu
          actions={[
            {
              id: 'download',
              label: m['app.servers.backups.download'](),
              icon: DownloadSimpleIcon,
              onSelect: save,
              disabled: download.isPending,
            },
            {
              id: 'create',
              label: m['app.servers.backups.new_server'](),
              icon: HardDrivesIcon,
              onSelect: () => backupStore.actions.open('create', target),
            },
            { ...removeAction(target), disabled: busy },
          ]}
        />
      </ItemActions>
      {open && <Contents backup={backup} />}
    </Item>
  );
}

function removeAction(target: BackupTarget): Action {
  return {
    id: 'delete',
    label: m['app.servers.action.delete'](),
    icon: TrashIcon,
    onSelect: () => backupStore.actions.open('remove', target),
    destructive: true,
  };
}

function KindBadge({ backup }: { backup: Backup }) {
  const label = kindLabel[backup.kind];
  return label && <Badge variant="secondary">{label()}</Badge>;
}

function Contents({ backup: { contents, skipped } }: { backup: Backup }) {
  return (
    <ItemFooter className="pl-11.5">
      <div className="w-full divide-y divide-border border-t border-border">
        <Stat
          label={m['app.servers.backups.worlds']()}
          value={formatBytes(contents.worlds)}
        />
        <Stat
          label={m['app.servers.backups.content']()}
          value={formatBytes(contents.content)}
        />
        <Stat
          label={m['app.servers.backups.other']()}
          value={formatBytes(contents.other)}
        />
        {skipped.length > 0 && (
          <div className="flex flex-col gap-1 py-1.5 text-xs text-muted-foreground">
            <p>
              {m['app.servers.backups.skipped']({ count: skipped.length })}.{' '}
              {m['app.servers.backups.skipped_hint']()}
            </p>
            <ul className="max-h-32 overflow-y-auto font-mono">
              {skipped.map((path) => (
                <li key={path} className="truncate" title={path}>
                  {path}
                </li>
              ))}
            </ul>
          </div>
        )}
      </div>
    </ItemFooter>
  );
}
