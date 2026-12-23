import {
  DownloadSimpleIcon,
  FileIcon,
  FolderIcon,
  FolderOpenIcon,
  FolderPlusIcon,
  PencilSimpleIcon,
  TextboxIcon,
  TrashIcon,
  UploadSimpleIcon,
} from '@phosphor-icons/react';
import { Fragment, useState } from 'react';

import { dialogApi } from '@/api/native/dialog';
import type { FileEntry, Server } from '@/api/server';
import type { Action } from '@/components/action-items';
import { ActionMenu } from '@/components/action-menu';
import { DropOverlay } from '@/components/drop-overlay';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Button } from '@/components/ui/button';
import {
  Item,
  ItemContent,
  ItemDescription,
  ItemMedia,
  ItemTitle,
} from '@/components/ui/item';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { VirtualList } from '@/components/virtual-list';
import { useFileDrop } from '@/hooks/use-file-drop';
import { formatBytes, formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { canOpen, fileName, joinPath } from '../model/files';
import {
  useDownloadFile,
  useServerFiles,
  useUploadFiles,
} from '../queries/files';
import type { ServerTabProps } from '../registry';
import { fileStore } from '../store';
import {
  NewFolderDialog,
  RemoveFileDialog,
  RenameFileDialog,
} from './files-dialogs';
import { FileEditorDialog } from './files-editor';
import { RemoteOffline } from './remote-offline';

const ROW_ESTIMATE = 52;
const ARCHIVE = [{ name: 'Zip', extensions: ['zip'] }];

export function ServerFilesTab({ server, remote }: ServerTabProps) {
  const online = remote.state === 'connected';
  const [folder, setFolder] = useState('');
  const [creating, setCreating] = useState(false);
  const files = useServerFiles(server, folder, online);
  const upload = useUploadFiles(server, folder);
  const { ref, drag } = useFileDrop<HTMLDivElement>({
    onDrop: (paths) => upload.mutate(paths),
    disabled: !online || upload.isPending,
  });

  const pickFiles = async () => {
    const paths = await dialogApi.pickFiles(
      m['app.servers.files.upload_title'](),
      [],
    );
    if (paths.length > 0) upload.mutate(paths);
  };

  if (!online) return <RemoteOffline remote={remote} />;

  return (
    <div ref={ref} className="relative flex min-h-0 flex-1 flex-col gap-3">
      <DropOverlay
        active={drag !== null}
        title={m['app.servers.files.drop_title']({
          target: folder || server.name,
        })}
        description={m['app.servers.files.drop_description']()}
      />
      <div className="flex items-center gap-2">
        <FolderTrail folder={folder} onOpen={setFolder} />
        <Button
          variant="outline"
          size="sm"
          className="ml-auto"
          onClick={() => setCreating(true)}
        >
          <FolderPlusIcon data-icon="inline-start" />
          {m['app.servers.files.new_folder']()}
        </Button>
        <Button size="sm" disabled={upload.isPending} onClick={pickFiles}>
          {upload.isPending ? (
            <Spinner data-icon="inline-start" />
          ) : (
            <UploadSimpleIcon data-icon="inline-start" />
          )}
          {m['app.servers.files.upload']()}
        </Button>
      </div>
      <QueryState
        query={files}
        pending={<Skeleton className="h-40" />}
        empty={
          <EmptyState
            className="flex-1"
            icon={<FolderOpenIcon />}
            description={m['app.servers.files.empty']()}
          />
        }
      >
        {(list) => (
          <VirtualList
            key={folder}
            items={list}
            getKey={(file) => file.name}
            estimateSize={ROW_ESTIMATE}
            renderItem={(file) => (
              <FileRow
                server={server}
                folder={folder}
                file={file}
                onOpenFolder={setFolder}
              />
            )}
          />
        )}
      </QueryState>
      <NewFolderDialog
        server={server}
        folder={folder}
        open={creating}
        onOpenChange={setCreating}
      />
      <RenameFileDialog server={server} />
      <RemoveFileDialog server={server} />
      <FileEditorDialog server={server} />
    </div>
  );
}

function FolderTrail({
  folder,
  onOpen,
}: {
  folder: string;
  onOpen: (folder: string) => void;
}) {
  const names = folder ? folder.split('/') : [];
  const trail = ['', ...names.map((_, i) => names.slice(0, i + 1).join('/'))];

  return (
    <Breadcrumb className="min-w-0">
      <BreadcrumbList>
        {trail.map((path) => {
          const label = path ? fileName(path) : m['app.servers.files.root']();
          return (
            <Fragment key={path}>
              {path && <BreadcrumbSeparator />}
              <BreadcrumbItem>
                {path === folder ? (
                  <BreadcrumbPage>{label}</BreadcrumbPage>
                ) : (
                  <BreadcrumbLink
                    render={
                      <button type="button" onClick={() => onOpen(path)} />
                    }
                  >
                    {label}
                  </BreadcrumbLink>
                )}
              </BreadcrumbItem>
            </Fragment>
          );
        })}
      </BreadcrumbList>
    </Breadcrumb>
  );
}

function FileRow({
  server,
  folder,
  file,
  onOpenFolder,
}: {
  server: Server;
  folder: string;
  file: FileEntry;
  onOpenFolder: (folder: string) => void;
}) {
  const download = useDownloadFile(server);
  const path = joinPath(folder, file.name);
  const FileGlyph = file.directory ? FolderIcon : FileIcon;
  const { open } = fileStore.actions;
  const openRow = file.directory
    ? () => onOpenFolder(path)
    : canOpen(file)
      ? () => open('edit', folder, file)
      : undefined;

  const save = async () => {
    const target = await dialogApi.saveFile(
      m['app.servers.files.download_title'](),
      file.directory ? `${file.name}.zip` : file.name,
      file.directory ? ARCHIVE : [],
    );
    if (target) download.mutate({ path, target });
  };

  const edit: Action[] = canOpen(file)
    ? [
        {
          id: 'edit',
          label: m['app.action.edit'](),
          icon: PencilSimpleIcon,
          onSelect: () => open('edit', folder, file),
        },
      ]
    : [];

  return (
    <div className="flex items-center gap-2 pr-3">
      <Item
        size="sm"
        className="min-w-0 flex-1 text-left"
        render={
          openRow ? <button type="button" onClick={openRow} /> : undefined
        }
      >
        <ItemMedia variant="icon">
          <FileGlyph weight={file.directory ? 'fill' : 'regular'} />
        </ItemMedia>
        <ItemContent className="min-w-0">
          <ItemTitle>{file.name}</ItemTitle>
          <ItemDescription className="line-clamp-1">
            {[
              !file.directory && formatBytes(file.size),
              file.modified && formatRelative(file.modified),
            ]
              .filter(Boolean)
              .join(' · ')}
          </ItemDescription>
        </ItemContent>
      </Item>
      {download.isPending && <Spinner className="text-muted-foreground" />}
      <ActionMenu
        actions={[
          ...edit,
          {
            id: 'download',
            label: m['app.servers.files.download'](),
            icon: DownloadSimpleIcon,
            onSelect: save,
            disabled: download.isPending,
          },
          {
            id: 'rename',
            label: m['app.servers.files.rename'](),
            icon: TextboxIcon,
            onSelect: () => open('rename', folder, file),
          },
          {
            id: 'delete',
            label: m['app.servers.action.delete'](),
            icon: TrashIcon,
            onSelect: () => open('remove', folder, file),
            destructive: true,
          },
        ]}
      />
    </div>
  );
}
