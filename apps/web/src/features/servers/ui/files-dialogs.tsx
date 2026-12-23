import type { Server } from '@/api/server';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { m } from '@/paraglide/messages.js';

import { joinPath } from '../model/files';
import { useCreateFolder, useMoveFile, useRemoveFile } from '../queries/files';
import { useFileDialog } from '../store';
import { NameDialog } from './name-dialog';

export function NewFolderDialog({
  server,
  folder,
  open,
  onOpenChange,
}: {
  server: Server;
  folder: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const create = useCreateFolder(server);
  const close = () => {
    onOpenChange(false);
    create.reset();
  };

  return (
    <NameDialog
      open={open}
      onClose={close}
      title={m['app.servers.files.new_folder']()}
      submitLabel={m['app.servers.files.create']()}
      initial=""
      pending={create.isPending}
      error={create.error}
      onSubmit={(name) =>
        create.mutate(joinPath(folder, name), { onSuccess: close })
      }
    />
  );
}

export function RenameFileDialog({ server }: { server: Server }) {
  const { dialog, folder, file, close } = useFileDialog();
  const move = useMoveFile(server);
  const done = () => {
    close();
    move.reset();
  };

  return (
    <NameDialog
      open={dialog === 'rename'}
      onClose={done}
      title={m['app.servers.files.rename']()}
      submitLabel={m['app.servers.files.rename']()}
      initial={file?.name ?? ''}
      pending={move.isPending}
      error={move.error}
      onSubmit={(name) => {
        if (!file) return;
        move.mutate(
          { path: joinPath(folder, file.name), to: joinPath(folder, name) },
          { onSuccess: done },
        );
      }}
    />
  );
}

export function RemoveFileDialog({ server }: { server: Server }) {
  const { dialog, folder, file, close } = useFileDialog();
  const remove = useRemoveFile(server);

  return (
    <ConfirmDialog
      open={dialog === 'remove'}
      onOpenChange={(next) => {
        if (next) return;
        close();
        remove.reset();
      }}
      title={m['app.servers.files.remove_title']({ name: file?.name ?? '' })}
      description={
        file?.directory
          ? m['app.servers.files.remove_folder_description']()
          : m['app.servers.files.remove_description']()
      }
      confirmLabel={m['app.servers.action.delete']()}
      pending={remove.isPending}
      error={remove.error}
      onConfirm={() => {
        if (file) {
          remove.mutate(joinPath(folder, file.name), { onSuccess: close });
        }
      }}
    />
  );
}
