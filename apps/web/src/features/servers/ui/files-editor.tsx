import {
  DownloadSimpleIcon,
  FileXIcon,
  SidebarSimpleIcon,
  XIcon,
} from '@phosphor-icons/react';
import { cn } from 'cn';
import { lazy, Suspense, useEffect, useRef, useState } from 'react';

import type { Server } from '@/api/server';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { m } from '@/paraglide/messages.js';

import type { OpenFile } from '../model/file-workspace';
import { canEdit, fileName, parentPath } from '../model/files';
import { useOpenFile } from '../queries/files';
import { useDrafts, workspaceStore } from '../store';
import { FileGlyph } from './files-icon';

const { change, close, setSidebar } = workspaceStore.actions;

const FileCode = lazy(async () => ({
  default: (await import('./files-code')).FileCode,
}));

export function FilesEditor({
  server,
  open,
  active,
  autoFocus,
  treeHidden,
  onShow,
  onDownload,
}: {
  server: Server;
  open: OpenFile[];
  active: string | null;
  autoFocus: boolean;
  treeHidden: boolean;
  onShow: (path: string) => void;
  onDownload: (path: string) => void;
}) {
  const drafts = useDrafts(server);
  const [slot, setSlot] = useState<HTMLDivElement | null>(null);
  const [closing, setClosing] = useState({ open: false, path: '' });
  const treeLabel = treeHidden
    ? m['app.servers.files.show_tree']()
    : m['app.servers.files.hide_tree']();

  const requestClose = (path: string) => {
    if (drafts[path]) setClosing({ open: true, path });
    else close(server, path);
  };

  return (
    <section className="flex min-w-0 flex-1 flex-col">
      <div className="flex h-9 shrink-0 items-center border-b border-border pr-4">
        <Button
          variant="ghost"
          size="icon-sm"
          className={cn(
            'mr-1 text-muted-foreground',
            treeHidden ? 'ml-2.5' : 'ml-1',
          )}
          aria-label={treeLabel}
          title={treeLabel}
          onClick={() => setSidebar({ hidden: !treeHidden })}
        >
          <SidebarSimpleIcon />
        </Button>
        <div className="flex h-full min-w-0 flex-1 overflow-x-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
          {open.map(({ path }) => (
            <FileTab
              key={path}
              path={path}
              active={path === active}
              dirty={drafts[path] !== undefined}
              ambiguous={open.some(
                (other) =>
                  other.path !== path &&
                  fileName(other.path) === fileName(path),
              )}
              onShow={() => {
                change(server, (workspace) => ({
                  ...workspace,
                  active: path,
                }));
                onShow(path);
              }}
              onClose={() => requestClose(path)}
            />
          ))}
        </div>
        <div ref={setSlot} className="ml-2 flex shrink-0 items-center" />
      </div>
      {open.map((file) => (
        <div
          key={file.path}
          className={cn(
            'min-h-0 flex-1 flex-col',
            file.path === active ? 'flex' : 'hidden',
          )}
        >
          <FilePane
            server={server}
            file={file}
            active={file.path === active}
            autoFocus={autoFocus}
            slot={slot}
            onDownload={() => onDownload(file.path)}
          />
        </div>
      ))}
      <ConfirmDialog
        open={closing.open}
        onOpenChange={(next) =>
          setClosing((current) => ({ ...current, open: next }))
        }
        title={m['app.servers.files.discard_title']({
          name: fileName(closing.path),
        })}
        description={m['app.servers.files.discard_description']()}
        confirmLabel={m['app.action.discard']()}
        onConfirm={() => {
          setClosing((current) => ({ ...current, open: false }));
          close(server, closing.path);
        }}
      />
    </section>
  );
}

function FileTab({
  path,
  active,
  dirty,
  ambiguous,
  onShow,
  onClose,
}: {
  path: string;
  active: boolean;
  dirty: boolean;
  ambiguous: boolean;
  onShow: () => void;
  onClose: () => void;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const name = fileName(path);
  const closeLabel = m['app.servers.files.close']({ name });

  useEffect(() => {
    if (active) ref.current?.scrollIntoView({ block: 'nearest' });
  }, [active]);

  return (
    <div
      ref={ref}
      className={cn(
        'group/tab relative flex shrink-0 items-center pr-1.5 text-muted-foreground after:absolute after:inset-x-0 after:bottom-0 after:h-0.5',
        active ? 'text-foreground after:bg-ember' : 'hover:text-foreground',
      )}
    >
      <button
        type="button"
        aria-current={active || undefined}
        title={path}
        className="flex h-full items-center gap-1.5 pr-1.5 pl-3 outline-none focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-inset"
        onClick={onShow}
        onAuxClick={(event) => {
          if (event.button === 1) onClose();
        }}
      >
        <FileGlyph name={name} />
        {name}
        {ambiguous && (
          <span className="text-muted-foreground">
            {fileName(parentPath(path)) || m['app.servers.files.root']()}
          </span>
        )}
        {dirty && (
          <span
            role="img"
            aria-label={m['app.servers.files.unsaved']()}
            title={m['app.servers.files.unsaved']()}
            className="size-1.5 rounded-full bg-ember"
          />
        )}
      </button>
      <Button
        variant="ghost"
        size="icon-xs"
        className={cn(
          !active &&
            'opacity-0 focus-visible:opacity-100 group-hover/tab:opacity-100',
        )}
        aria-label={closeLabel}
        title={closeLabel}
        onClick={onClose}
      >
        <XIcon />
      </Button>
    </div>
  );
}

function FilePane({
  server,
  file: { path, size },
  active,
  autoFocus,
  slot,
  onDownload,
}: {
  server: Server;
  file: OpenFile;
  active: boolean;
  autoFocus: boolean;
  slot: HTMLElement | null;
  onDownload: () => void;
}) {
  const drafts = useDrafts(server);
  const [draft] = useState(() => drafts[path]);
  const editable = canEdit(size);
  const query = useOpenFile(server, path, editable && !draft);
  const code = { server, path, active, autoFocus, slot };

  if (draft) {
    return (
      <Suspense fallback={<PanePending />}>
        <FileCode {...code} source={draft} />
      </Suspense>
    );
  }
  if (!editable) {
    return (
      <Unreadable
        description={m['app.servers.files.too_large']()}
        onDownload={onDownload}
      />
    );
  }
  return (
    <QueryState query={query} pending={<PanePending />}>
      {(text) =>
        text ? (
          <Suspense fallback={<PanePending />}>
            <FileCode {...code} source={text} />
          </Suspense>
        ) : (
          <Unreadable
            description={m['app.servers.files.unreadable']()}
            onDownload={onDownload}
          />
        )
      }
    </QueryState>
  );
}

function PanePending() {
  return (
    <div className="flex animate-in flex-col gap-2 p-4 fade-in fill-mode-backwards delay-200">
      <Skeleton className="h-3.5 w-64" />
      <Skeleton className="h-3.5 w-48" />
      <Skeleton className="h-3.5 w-56" />
    </div>
  );
}

function Unreadable({
  description,
  onDownload,
}: {
  description: string;
  onDownload: () => void;
}) {
  return (
    <EmptyState
      className="flex-1"
      icon={<FileXIcon />}
      description={description}
      action={
        <Button variant="outline" size="sm" onClick={onDownload}>
          <DownloadSimpleIcon data-icon="inline-start" />
          {m['app.servers.files.download']()}
        </Button>
      }
    />
  );
}
