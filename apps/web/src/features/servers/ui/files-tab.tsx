import {
  ArrowsClockwiseIcon,
  ClipboardTextIcon,
  DownloadSimpleIcon,
  FolderOpenIcon,
  MagnifyingGlassIcon,
  ScissorsIcon,
  TextboxIcon,
  TrashIcon,
} from '@phosphor-icons/react';
import { useSelector } from '@tanstack/react-store';
import { cn } from 'cn';
import { type KeyboardEvent, useEffect, useRef, useState } from 'react';

import { dialogApi } from '@/api/native/dialog';
import type { Server } from '@/api/server';
import { type Action, ActionItems } from '@/components/action-items';
import { EmptyState } from '@/components/empty-state';
import { ErrorText } from '@/components/error-text';
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from '@/components/ui/context-menu';
import { Skeleton } from '@/components/ui/skeleton';
import { useFileDrop } from '@/hooks/use-file-drop';
import { useItemDrag } from '@/hooks/use-item-drag';
import { m } from '@/paraglide/messages.js';

import {
  NO_SELECTION,
  type Selection,
  selectOnly,
} from '../model/file-selection';
import { type FileNode, treeNodes, treeRows } from '../model/file-tree';
import { expandTo, openFile, toggleFolder } from '../model/file-workspace';
import {
  canMoveInto,
  fileName,
  joinPath,
  outermost,
  parentPath,
} from '../model/files';
import {
  type UploadPlan,
  useDownloadFile,
  useDownloadFiles,
  useFileTree,
  useMoveFiles,
  useRefreshFiles,
  useUploadClashes,
  useUploadFiles,
} from '../queries/files';
import type { ServerTabProps } from '../registry';
import { fileStore, useCutPaths, useWorkspace, workspaceStore } from '../store';
import {
  folderLabel,
  NewFileDialog,
  NewFolderDialog,
  RemoveFilesDialog,
  RenameFileDialog,
  ReplaceFilesDialog,
  type Replacement,
} from './files-dialogs';
import { FilesEditor } from './files-editor';
import { FilesResizer } from './files-resizer';
import { FilesStatus } from './files-status';
import { addActions, FilesToolbar } from './files-toolbar';
import { FilesTree } from './files-tree';
import { RemoteOffline } from './remote-offline';

const SPRING_OPEN_MS = 700;
const ARCHIVE = [{ name: 'Zip', extensions: ['zip'] }];

const { change, cut, clearClipboard, setSidebar, sortBy } =
  workspaceStore.actions;

export function ServerFilesTab({ server, remote }: ServerTabProps) {
  if (remote.state !== 'connected') return <RemoteOffline remote={remote} />;
  return <FileExplorer server={server} />;
}

function FileExplorer({ server }: { server: Server }) {
  const { expanded, open, active, upload } = useWorkspace(server);
  const sort = useSelector(workspaceStore, (state) => state.sort);
  const sidebar = useSelector(workspaceStore, (state) => state.sidebar);
  const cutPaths = useCutPaths(server);
  const [selection, setSelection] = useState<Selection>(() =>
    active ? selectOnly(active) : NO_SELECTION,
  );
  const [search, setSearch] = useState<string | null>(null);
  const [autoFocus, setAutoFocus] = useState(false);
  const [replacing, setReplacing] = useState<{
    open: boolean;
    replacement: Replacement | null;
  }>({ open: false, replacement: null });
  const treeRef = useRef<HTMLDivElement>(null);
  const searchRef = useRef<HTMLInputElement>(null);

  const { root, folders } = useFileTree(server, expanded);
  const refresh = useRefreshFiles(server);
  const clashes = useUploadClashes(server);
  const uploadFiles = useUploadFiles(server);
  const download = useDownloadFile(server);
  const downloadAll = useDownloadFiles(server);
  const move = useMoveFiles(server);

  const rows = treeRows(folders, expanded, sort, search ?? '');
  const nodes = treeNodes(rows);
  const chosen = nodes.filter(({ path }) => selection.paths.has(path));
  const compact = open.length > 0;
  const busy = upload !== null || clashes.isPending;
  const focused = nodes.find(({ path }) => path === selection.active);
  const folder =
    focused && selection.paths.has(focused.path)
      ? focused.directory
        ? focused.path
        : parentPath(focused.path)
      : '';
  const canPaste = cutPaths !== null && canMoveInto(cutPaths, folder);

  const focusTree = () => treeRef.current?.focus();
  const reveal = (path: string) => {
    change(server, (workspace) => expandTo(workspace, parentPath(path)));
    setSelection(selectOnly(path));
  };
  const show = (file: { path: string; size: number }) => {
    setAutoFocus(true);
    change(server, (workspace) =>
      openFile(workspace, { path: file.path, size: file.size }),
    );
  };
  const toggle = ({ path }: { path: string }) =>
    change(server, (workspace) => toggleFolder(workspace, path));

  const sendFiles = (plan: UploadPlan) => {
    change(server, (workspace) => expandTo(workspace, plan.folder));
    uploadFiles.mutate(plan, {
      onSuccess: (paths) => setSelection(selectOnly(...paths)),
    });
  };
  const planUpload = (plan: UploadPlan) =>
    clashes.mutate(plan, {
      onSuccess: (names) => {
        if (names.length === 0) sendFiles(plan);
        else setReplacing({ open: true, replacement: { ...plan, names } });
      },
    });
  const pickFiles = async () => {
    const paths = await dialogApi.pickFiles(
      m['app.servers.files.upload_title']({ folder: folderLabel(folder) }),
      [],
    );
    if (paths.length > 0) planUpload({ folder, paths });
  };

  const saveFile = async ({
    path,
    directory,
  }: {
    path: string;
    directory: boolean;
  }) => {
    const target = await dialogApi.saveFile(
      m['app.servers.files.download_title'](),
      directory ? `${fileName(path)}.zip` : fileName(path),
      directory ? ARCHIVE : [],
    );
    if (target) download.mutate({ path, target });
  };
  const saveChosen = async () => {
    const files = outermost(chosen);
    if (files.length === 1) return saveFile(files[0]);
    const target = await dialogApi.pickFolder(
      m['app.servers.files.download_folder'](),
    );
    if (target) downloadAll.mutate({ files, folder: target });
  };

  const moveInto = (paths: string[], target: string) => {
    const moves = paths
      .filter((path) => parentPath(path) !== target)
      .map((path) => ({ from: path, to: joinPath(target, fileName(path)) }));
    change(server, (workspace) => expandTo(workspace, target));
    move.mutate(moves, {
      onSuccess: () => setSelection(selectOnly(...moves.map(({ to }) => to))),
    });
  };
  const cutChosen = () =>
    cut(
      server,
      outermost(chosen).map(({ path }) => path),
    );
  const paste = () => {
    if (!cutPaths || !canPaste) return;
    moveInto(cutPaths, folder);
    clearClipboard();
  };

  const { ref, drag: incoming } = useFileDrop<HTMLDivElement>({
    onDrop: (paths, zone) => planUpload({ folder: zone ?? '', paths }),
    disabled: busy,
  });
  const { drag: moving, start } = useItemDrag<FileNode>({
    labelRef: ref,
    accepts: (items, zone) =>
      canMoveInto(
        items.map(({ path }) => path),
        zone,
      ),
    onDrop: (items, zone) =>
      moveInto(
        items.map(({ path }) => path),
        zone,
      ),
  });
  const dropZone = incoming ? (incoming.zone ?? '') : (moving?.zone ?? null);

  useEffect(() => {
    if (!dropZone) return;
    const timer = setTimeout(
      () => change(server, (workspace) => expandTo(workspace, dropZone)),
      SPRING_OPEN_MS,
    );
    return () => clearTimeout(timer);
  }, [dropZone, server]);

  useEffect(() => {
    const openSearch = (event: globalThis.KeyboardEvent) => {
      if (event.defaultPrevented || event.key.toLowerCase() !== 'f') return;
      if (!(event.ctrlKey || event.metaKey) || event.shiftKey || event.altKey) {
        return;
      }
      const target = event.target as Element;
      if (target.closest('[role=dialog], [role=alertdialog]')) return;
      event.preventDefault();
      setSidebar({ hidden: false });
      setSearch((current) => current ?? '');
      searchRef.current?.select();
    };
    window.addEventListener('keydown', openSearch);
    return () => window.removeEventListener('keydown', openSearch);
  }, []);

  const adding = addActions({
    uploading: busy,
    onUpload: pickFiles,
    onNewFile: () => fileStore.actions.create('new-file', folder),
    onNewFolder: () => fileStore.actions.create('new-folder', folder),
  });
  const pasting: Action[] = cutPaths
    ? [
        {
          id: 'paste',
          label: m['app.servers.files.paste'](),
          icon: ClipboardTextIcon,
          onSelect: paste,
          disabled: !canPaste,
          shortcut: 'Ctrl+V',
        },
      ]
    : [];
  const single = chosen.length === 1 ? chosen[0] : null;
  const changing: Action[] = [
    {
      id: 'download',
      label: m['app.servers.files.download'](),
      icon: DownloadSimpleIcon,
      onSelect: saveChosen,
      disabled: download.isPending || downloadAll.isPending,
    },
    {
      id: 'cut',
      label: m['app.servers.files.cut'](),
      icon: ScissorsIcon,
      onSelect: cutChosen,
      shortcut: 'Ctrl+X',
    },
    ...(single
      ? [
          {
            id: 'rename',
            label: m['app.servers.files.rename'](),
            icon: TextboxIcon,
            onSelect: () => fileStore.actions.open('rename', [single]),
            shortcut: 'F2',
          },
        ]
      : []),
    {
      id: 'delete',
      label: m['app.servers.action.delete'](),
      icon: TrashIcon,
      onSelect: () => fileStore.actions.open('remove', outermost(chosen)),
      destructive: true,
      shortcut: 'Del',
    },
  ];
  const refreshing: Action = {
    id: 'refresh',
    label: m['app.servers.files.refresh'](),
    icon: ArrowsClockwiseIcon,
    onSelect: refresh,
    shortcut: 'F5',
  };
  const opening: Action[] =
    single && !single.directory
      ? [
          {
            id: 'open',
            label: m['app.servers.files.open'](),
            icon: FolderOpenIcon,
            onSelect: () => show(single),
          },
        ]
      : [];
  const menu =
    chosen.length === 0
      ? [adding, [...pasting, refreshing]]
      : single?.directory
        ? [[...adding, ...pasting], changing]
        : [[...opening, ...changing]];

  const command = (event: KeyboardEvent) => {
    const ctrl = event.ctrlKey || event.metaKey;
    const key = ctrl ? `Ctrl+${event.key.toUpperCase()}` : event.key;
    if (key === 'Escape') {
      if (cutPaths) clearClipboard();
      else setSelection(NO_SELECTION);
      return;
    }
    const shortcut = key === 'Delete' ? 'Del' : key;
    const action = [
      ...(chosen.length > 0 ? changing : []),
      ...pasting,
      refreshing,
    ].find((item) => item.shortcut === shortcut);
    if (!action) return;
    event.preventDefault();
    if (!action.disabled) action.onSelect();
  };

  return (
    <div
      ref={ref}
      data-drop-zone=""
      className={cn(
        'relative flex min-h-0 flex-1 flex-col',
        compact ? '-m-4' : '-mx-2 -mt-2',
      )}
    >
      <div className="flex min-h-0 flex-1">
        <aside
          className={cn(
            'min-h-0 min-w-0 flex-col',
            compact && sidebar.hidden ? 'hidden' : 'flex',
            compact ? 'shrink-0' : 'flex-1',
          )}
          style={compact ? { width: sidebar.width } : undefined}
        >
          <FilesToolbar
            compact={compact}
            folder={folderLabel(folder)}
            actions={adding}
            search={search}
            onSearch={setSearch}
            onSearchDone={focusTree}
            searchRef={searchRef}
          />
          <ContextMenu>
            <ContextMenuTrigger className="flex min-h-0 flex-1 flex-col">
              {root.isPending ? (
                <TreePending compact={compact} />
              ) : root.data === undefined ? (
                <ErrorText error={root.error} />
              ) : rows.length === 0 ? (
                <EmptyState
                  className="flex-1"
                  icon={search ? <MagnifyingGlassIcon /> : <FolderOpenIcon />}
                  title={
                    search
                      ? m['app.servers.files.search_empty']()
                      : m['app.servers.files.empty']()
                  }
                  description={
                    search ? undefined : m['app.servers.files.empty_hint']()
                  }
                />
              ) : (
                <FilesTree
                  treeRef={treeRef}
                  label={m['app.servers.files.root']()}
                  rows={rows}
                  compact={compact}
                  selection={selection}
                  onSelect={setSelection}
                  onOpen={show}
                  onToggle={toggle}
                  onDragStart={(event, node) =>
                    start(
                      event,
                      selection.paths.has(node.path)
                        ? outermost(chosen)
                        : [node],
                    )
                  }
                  onCommand={command}
                  loading={(path) => !folders.get(path)?.files}
                  cut={cutPaths}
                  dropZone={dropZone}
                  search={search ?? ''}
                  sort={sort}
                  onSort={sortBy}
                />
              )}
            </ContextMenuTrigger>
            <ContextMenuContent className="w-52">
              {menu.map((actions, index) => (
                <div key={actions[0].id}>
                  {index > 0 && <ContextMenuSeparator />}
                  <ActionItems
                    actions={actions}
                    item={ContextMenuItem}
                    separator={ContextMenuSeparator}
                  />
                </div>
              ))}
            </ContextMenuContent>
          </ContextMenu>
        </aside>
        {compact && (
          <>
            {!sidebar.hidden && (
              <FilesResizer
                width={sidebar.width}
                onResize={(width) => setSidebar({ width })}
              />
            )}
            <FilesEditor
              server={server}
              open={open}
              active={active}
              autoFocus={autoFocus}
              treeHidden={sidebar.hidden}
              onShow={(path) => {
                setAutoFocus(true);
                reveal(path);
              }}
              onDownload={(path) => saveFile({ path, directory: false })}
            />
          </>
        )}
      </div>
      <FilesStatus
        compact={compact}
        total={nodes.length}
        chosen={chosen}
        actions={changing}
        upload={upload}
        onStopUpload={() =>
          change(server, (workspace) => ({
            ...workspace,
            upload: workspace.upload && { ...workspace.upload, stopping: true },
          }))
        }
        cut={cutPaths}
        pasteFolder={folderLabel(folder)}
        canPaste={canPaste}
        onPaste={paste}
        onClearCut={clearClipboard}
        onClearSelection={() => setSelection(NO_SELECTION)}
      />
      {incoming && (
        <DragLabel
          text={m['app.servers.files.drop']({
            count: incoming.count,
            folder: folderLabel(incoming.zone ?? ''),
          })}
        />
      )}
      {moving && (
        <DragLabel
          text={
            moving.zone === null
              ? moving.items.length === 1
                ? moving.items[0].name
                : m['app.servers.files.items']({ count: moving.items.length })
              : m['app.servers.files.move']({
                  count: moving.items.length,
                  folder: folderLabel(moving.zone),
                })
          }
        />
      )}
      <NewFileDialog
        server={server}
        onCreated={(path) => {
          reveal(path);
          show({ path, size: 0 });
        }}
      />
      <NewFolderDialog server={server} onCreated={reveal} />
      <RenameFileDialog server={server} onRenamed={reveal} />
      <RemoveFilesDialog
        server={server}
        onRemoved={() => setSelection(NO_SELECTION)}
      />
      <ReplaceFilesDialog
        {...replacing}
        onClose={() => setReplacing((state) => ({ ...state, open: false }))}
        onConfirm={sendFiles}
      />
    </div>
  );
}

function DragLabel({ text }: { text: string }) {
  return (
    <div
      role="status"
      className="pointer-events-none fixed top-[calc(var(--drag-y)+14px)] left-[calc(var(--drag-x)+14px)] z-50 flex max-w-72 items-center gap-2 bg-foreground px-2.5 py-1.5 font-medium text-background shadow-lg"
    >
      <span className="truncate">{text}</span>
    </div>
  );
}

function TreePending({ compact }: { compact: boolean }) {
  return (
    <div
      className={cn(
        'flex animate-in flex-col gap-3 py-2 fade-in fill-mode-backwards delay-200',
        compact ? 'px-4' : 'px-2',
      )}
    >
      <Skeleton className="h-4 w-40" />
      <Skeleton className="h-4 w-56" />
      <Skeleton className="h-4 w-48" />
    </div>
  );
}
