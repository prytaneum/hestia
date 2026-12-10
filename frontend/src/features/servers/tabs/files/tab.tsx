import { FolderOpenIcon } from '@phosphor-icons/react';
import { useQuery } from '@tanstack/react-query';

import { Empty } from '@/components/layout/empty';
import { Bone } from '@/components/layout/skeleton';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { FileEditor } from '@/features/servers/components';
import { FileNameDialog } from '@/features/servers/dialogs';
import { useDropzone } from '@/hooks/use-dropzone';
import { ANY_FILE } from '@/lib/file-drop';
import { cn } from '@/lib/utils';
import { m } from '@/paraglide/messages.js';
import { filesQueries } from '@/queries/files';
import { FileRow } from './row';
import { FilesToolbar } from './toolbar';
import { useFileActions } from './use-file-actions';

export function ServerFilesTab({
  id,
  running,
  path,
  file,
  onNavigate,
  onOpenFile,
}: {
  id: string;
  running: boolean;
  path: string;
  file?: string;
  onNavigate: (path: string) => void;
  onOpenFile: (file?: string) => void;
}) {
  const listing = useQuery(filesQueries.list(id, path));
  const entries = listing.data ?? [];
  const actions = useFileActions({
    id,
    path,
    names: entries.map((entry) => entry.name),
    onOpenFile,
  });
  const { getRootProps, isDragActive } = useDropzone<HTMLDivElement>({
    accept: [ANY_FILE],
    onDrop: actions.importHere,
    disabled: file !== undefined,
  });

  if (file !== undefined) {
    return (
      <FileEditor
        id={id}
        path={file}
        running={running}
        onClose={() => onOpenFile(undefined)}
      />
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <FilesToolbar
        path={path}
        onNavigate={onNavigate}
        empty={entries.length === 0}
        actions={actions}
      />

      <div
        {...getRootProps()}
        className={cn(
          'flex min-h-0 flex-1 flex-col',
          isDragActive && 'outline outline-1 outline-primary outline-dashed',
        )}
      >
        {listing.isPending ? (
          <Bone className="h-40" />
        ) : entries.length === 0 ? (
          <Empty
            className="flex-1"
            icon={FolderOpenIcon}
            description={m['server.files.drop_hint']()}
          >
            {m['server.files.empty']()}
          </Empty>
        ) : (
          <div className="divide-y divide-border border border-border">
            {entries.map((entry) => (
              <FileRow
                key={entry.path}
                entry={entry}
                onOpen={() =>
                  entry.dir ? onNavigate(entry.path) : onOpenFile(entry.path)
                }
                actions={actions}
              />
            ))}
          </div>
        )}
      </div>

      <FileNameDialog prompt={actions.prompt} onClose={actions.closePrompt} />
      <ConfirmDialog
        open={actions.removing !== null}
        onOpenChange={(open) => !open && actions.cancelRemove()}
        title={m['server.files.delete.title']()}
        description={m['server.files.delete.description']({
          count: actions.removing?.length ?? 0,
        })}
        destructive
        confirmLabel={m['app.action.delete']()}
        onConfirm={actions.confirmRemove}
      />
    </div>
  );
}
