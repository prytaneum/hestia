import {
  ArchiveIcon,
  FilePlusIcon,
  FolderPlusIcon,
  TrashIcon,
  UploadSimpleIcon,
} from '@phosphor-icons/react';

import { dialog } from '@/api';
import { Button } from '@/components/ui/button';
import { TabToolbar } from '@/features/entry';
import { m } from '@/paraglide/messages.js';
import { Crumbs } from './crumbs';
import type { FileActions } from './use-file-actions';

export function FilesToolbar({
  path,
  onNavigate,
  empty,
  actions,
}: {
  path: string;
  onNavigate: (path: string) => void;
  empty: boolean;
  actions: FileActions;
}) {
  const { selected, busy } = actions;
  return (
    <TabToolbar>
      <Crumbs path={path} onNavigate={onNavigate} />
      {selected ? (
        <>
          <Button variant="ghost" size="sm" onClick={actions.stopSelecting}>
            {m['app.action.cancel']()}
          </Button>
          <Button
            variant="outline"
            size="sm"
            data-icon="inline-start"
            disabled={busy || selected.size === 0}
            onClick={() => actions.askCompress([...selected], 'archive')}
          >
            <ArchiveIcon />
            {m['server.files.action.compress']()}
          </Button>
          <Button
            variant="destructive"
            size="sm"
            data-icon="inline-start"
            disabled={busy || selected.size === 0}
            onClick={() => actions.askRemove([...selected])}
          >
            <TrashIcon />
            {m['server.files.delete_count']({ count: selected.size })}
          </Button>
        </>
      ) : (
        <>
          {!empty && (
            <Button variant="ghost" size="sm" onClick={actions.startSelecting}>
              {m['app.action.select']()}
            </Button>
          )}
          <Button
            variant="outline"
            size="sm"
            data-icon="inline-start"
            onClick={actions.askNewFile}
          >
            <FilePlusIcon />
            {m['server.files.new_file']()}
          </Button>
          <Button
            variant="outline"
            size="sm"
            data-icon="inline-start"
            onClick={actions.askNewFolder}
          >
            <FolderPlusIcon />
            {m['server.files.new_folder']()}
          </Button>
          <Button
            variant="outline"
            size="sm"
            data-icon="inline-start"
            disabled={actions.uploading}
            onClick={async () => actions.importHere(await dialog.pickFiles())}
          >
            <UploadSimpleIcon />
            {m['server.files.upload']()}
          </Button>
        </>
      )}
    </TabToolbar>
  );
}
