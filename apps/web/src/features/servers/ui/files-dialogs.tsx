import type { Server } from '@/api/server';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { NameDialog } from '@/components/name-dialog';
import { m } from '@/paraglide/messages.js';

import { fileName, joinPath, parentPath, stemLength } from '../model/files';
import {
  type UploadPlan,
  useCreateFile,
  useCreateFolder,
  useRemoveFiles,
  useRenameFile,
} from '../queries/files';
import { useFileDialog } from '../store';

export function folderLabel(folder: string): string {
  return fileName(folder) || m['app.servers.files.root']();
}

export function NewFileDialog({
  server,
  onCreated,
}: {
  server: Server;
  onCreated: (path: string) => void;
}) {
  const { dialog, folder, close } = useFileDialog();
  const create = useCreateFile(server);
  const done = () => {
    close();
    create.reset();
  };

  return (
    <NameDialog
      open={dialog === 'new-file'}
      onClose={done}
      title={m['app.servers.files.new_file']()}
      description={m['app.servers.files.create_in']({
        folder: folderLabel(folder),
      })}
      submitLabel={m['app.servers.files.create']()}
      initial=""
      pending={create.isPending}
      error={create.error}
      onSubmit={(name) => {
        const path = joinPath(folder, name);
        create.mutate(path, {
          onSuccess: () => {
            done();
            onCreated(path);
          },
        });
      }}
    />
  );
}

export function NewFolderDialog({
  server,
  onCreated,
}: {
  server: Server;
  onCreated: (path: string) => void;
}) {
  const { dialog, folder, close } = useFileDialog();
  const create = useCreateFolder(server);
  const done = () => {
    close();
    create.reset();
  };

  return (
    <NameDialog
      open={dialog === 'new-folder'}
      onClose={done}
      title={m['app.servers.files.new_folder']()}
      description={m['app.servers.files.create_in']({
        folder: folderLabel(folder),
      })}
      submitLabel={m['app.servers.files.create']()}
      initial=""
      pending={create.isPending}
      error={create.error}
      onSubmit={(name) => {
        const path = joinPath(folder, name);
        create.mutate(path, {
          onSuccess: () => {
            done();
            onCreated(path);
          },
        });
      }}
    />
  );
}

export function RenameFileDialog({
  server,
  onRenamed,
}: {
  server: Server;
  onRenamed: (path: string) => void;
}) {
  const { dialog, targets, close } = useFileDialog();
  const rename = useRenameFile(server);
  const [target] = targets;
  const name = target?.name ?? '';
  const done = () => {
    close();
    rename.reset();
  };

  return (
    <NameDialog
      open={dialog === 'rename'}
      onClose={done}
      title={m['app.servers.files.rename']()}
      submitLabel={m['app.servers.files.rename']()}
      initial={name}
      selected={target?.directory ? name.length : stemLength(name)}
      pending={rename.isPending}
      error={rename.error}
      onSubmit={(next) => {
        if (!target) return;
        const to = joinPath(parentPath(target.path), next);
        rename.mutate(
          { from: target.path, to },
          {
            onSuccess: () => {
              done();
              onRenamed(to);
            },
          },
        );
      }}
    />
  );
}

export function RemoveFilesDialog({
  server,
  onRemoved,
}: {
  server: Server;
  onRemoved: () => void;
}) {
  const { dialog, targets, close } = useFileDialog();
  const remove = useRemoveFiles(server);
  const [target] = targets;
  const many = targets.length > 1;

  return (
    <ConfirmDialog
      open={dialog === 'remove'}
      onOpenChange={(next) => {
        if (next) return;
        close();
        remove.reset();
      }}
      title={
        many
          ? m['app.servers.files.remove_many_title']({
              count: String(targets.length),
            })
          : m['app.servers.files.remove_title']({ name: target?.name ?? '' })
      }
      description={
        many
          ? m['app.servers.files.remove_many_description']()
          : target?.directory
            ? m['app.servers.files.remove_folder_description']()
            : m['app.servers.files.remove_description']()
      }
      confirmLabel={m['app.servers.action.delete']()}
      pending={remove.isPending}
      error={remove.error}
      onConfirm={() =>
        remove.mutate(
          targets.map(({ path }) => path),
          {
            onSuccess: () => {
              close();
              onRemoved();
            },
          },
        )
      }
    />
  );
}

export interface Replacement extends UploadPlan {
  names: string[];
}

export function ReplaceFilesDialog({
  replacement,
  open,
  onClose,
  onConfirm,
}: {
  replacement: Replacement | null;
  open: boolean;
  onClose: () => void;
  onConfirm: (plan: UploadPlan) => void;
}) {
  const names = replacement?.names ?? [];

  return (
    <ConfirmDialog
      open={open}
      onOpenChange={(next) => !next && onClose()}
      title={m['app.servers.files.replace_title']({
        count: names.length,
        name: names[0] ?? '',
      })}
      description={m['app.servers.files.replace_description']({
        count: names.length,
        folder: folderLabel(replacement?.folder ?? ''),
        names: names.join(', '),
      })}
      confirmLabel={m['app.servers.files.replace']()}
      onConfirm={() => {
        onClose();
        if (replacement) onConfirm(replacement);
      }}
    />
  );
}
