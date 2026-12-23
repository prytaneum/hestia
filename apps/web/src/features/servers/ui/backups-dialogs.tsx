import { ArchiveIcon, HardDrivesIcon } from '@phosphor-icons/react';
import { useNavigate } from '@tanstack/react-router';

import type { Server } from '@/api/server';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { EmptyState } from '@/components/empty-state';
import { NameDialog } from '@/components/name-dialog';
import { QueryState } from '@/components/query-state';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Skeleton } from '@/components/ui/skeleton';
import { formatMoment } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { isAlive } from '../model/status';
import {
  useOrphanedBackups,
  useRemoveBackup,
  useRestoreBackup,
  useServerFromBackup,
} from '../queries/backups';
import { backupStore, useBackupDialog } from '../store';
import { BackupRow } from './backups-row';

export function RestoreBackupDialog({ server }: { server: Server }) {
  const { dialog, target, close } = useBackupDialog();
  const restore = useRestoreBackup(server);
  const time = target ? formatMoment(target.backup.createdAt) : '';

  return (
    <ConfirmDialog
      open={dialog === 'restore'}
      onOpenChange={(next) => !next && close()}
      title={m['app.servers.backups.restore_title']()}
      description={
        isAlive(server.status)
          ? m['app.servers.backups.restore_running']({ time })
          : m['app.servers.backups.restore_stopped']({ time })
      }
      confirmLabel={m['app.servers.backups.restore']()}
      destructive={false}
      onConfirm={() => {
        if (target) restore.mutate(target.backup);
        close();
      }}
    />
  );
}

export function ServerFromBackupDialog() {
  const { dialog, target, close } = useBackupDialog();
  const create = useServerFromBackup();
  const navigate = useNavigate();
  const done = () => {
    close();
    create.reset();
  };

  return (
    <NameDialog
      open={dialog === 'create'}
      onClose={done}
      title={m['app.servers.backups.new_server']()}
      submitLabel={m['app.servers.backups.create_submit']()}
      initial={target?.backup.server ?? ''}
      unchanged="allow"
      pending={create.isPending}
      error={create.error}
      onSubmit={(name) => {
        if (!target) return;
        create.mutate(
          { target, name },
          {
            onSuccess: ({ id }) => {
              done();
              navigate({
                to: '/servers/$remote/$serverId',
                params: { remote: target.remote, serverId: id },
              });
            },
          },
        );
      }}
    />
  );
}

export function RemoveBackupDialog() {
  const { dialog, target, close } = useBackupDialog();
  const remove = useRemoveBackup();

  return (
    <ConfirmDialog
      open={dialog === 'remove'}
      onOpenChange={(next) => {
        if (next) return;
        close();
        remove.reset();
      }}
      title={m['app.servers.backups.remove_title']()}
      description={m['app.servers.backups.remove_description']({
        time: target ? formatMoment(target.backup.createdAt) : '',
      })}
      confirmLabel={m['app.servers.action.delete']()}
      pending={remove.isPending}
      error={remove.error}
      onConfirm={() => {
        if (target) remove.mutate(target, { onSuccess: close });
      }}
    />
  );
}

export function DeletedServersDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const backups = useOrphanedBackups(open);

  return (
    <>
      <Dialog open={open} onOpenChange={onOpenChange}>
        <DialogContent className="sm:max-w-2xl">
          <DialogHeader>
            <DialogTitle>
              {m['app.servers.backups.deleted_title']()}
            </DialogTitle>
            <DialogDescription>
              {m['app.servers.backups.deleted_description']()}
            </DialogDescription>
          </DialogHeader>
          <QueryState
            query={backups}
            pending={<Skeleton className="h-40" />}
            empty={
              <EmptyState
                icon={<ArchiveIcon />}
                title={m['app.servers.backups.deleted_empty']()}
              />
            }
          >
            {(list) => (
              <div className="max-h-96 divide-y divide-border overflow-y-auto border border-border">
                {list.map((target) => (
                  <BackupRow
                    key={target.backup.id}
                    {...target}
                    title={target.backup.server}
                  >
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => backupStore.actions.open('create', target)}
                    >
                      <HardDrivesIcon data-icon="inline-start" />
                      {m['app.servers.backups.restore']()}
                    </Button>
                  </BackupRow>
                ))}
              </div>
            )}
          </QueryState>
        </DialogContent>
      </Dialog>
      <ServerFromBackupDialog />
      <RemoveBackupDialog />
    </>
  );
}
