import {
  ArrowCircleUpIcon,
  LockSimpleIcon,
  MagnifyingGlassIcon,
  PowerIcon,
} from '@phosphor-icons/react';
import { useState } from 'react';

import type { Folder } from '@/api/content';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { DropOverlay } from '@/components/drop-overlay';
import { EmptyState } from '@/components/empty-state';
import { ErrorText } from '@/components/error-text';
import { QueryState } from '@/components/query-state';
import { SearchInput } from '@/components/search-input';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Toggle } from '@/components/ui/toggle';
import { VirtualList } from '@/components/virtual-list';
import { useFileDrop } from '@/hooks/use-file-drop';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import type { ContentHost } from '../model/host';
import { fileKey, kindIcon, kindLabel } from '../model/kinds';
import {
  type BulkAction,
  type InstalledFile,
  type PendingUpdate,
  useBulkContent,
  useImportFiles,
  useInstalled,
  useInstalledUpdates,
  useUpdateInstalled,
} from '../queries/files';
import { type PendingInstall, usePendingInstalls } from '../queries/installs';
import { BROWSE_ALL, BrowseDialog, type BrowseSection } from './browse-dialog';
import { AddContentButton } from './installed-list-add';
import { PendingRow } from './installed-list-pending';
import { ContentRow } from './installed-list-row';
import { SelectionBar } from './installed-list-selection';

const ALL = 'all';
const ROW_ESTIMATE = 56;
const TRIGGER =
  'h-auto flex-none px-0 py-2 after:bg-ember group-data-horizontal/tabs:after:bottom-0';

type Row = { pending: PendingInstall } | { file: InstalledFile };

export function ContentList({
  host,
  folders,
  locked,
}: {
  host: ContentHost;
  folders: Folder[];
  locked?: string;
}) {
  const { store } = host;
  const installed = useInstalled(store, folders);
  const list = installed.data ?? [];
  const updates = useInstalledUpdates(
    store,
    folders,
    list.some((file) => file.source !== null),
  );
  const updateAll = useUpdateInstalled(store);
  const bulk = useBulkContent(store);
  const [search, setSearch] = useState('');
  const [type, setType] = useState<string>(ALL);
  const [onlyUpdates, setOnlyUpdates] = useState(false);
  const [onlyDisabled, setOnlyDisabled] = useState(false);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const [confirmingRemove, setConfirmingRemove] = useState(false);
  const [browsing, setBrowsing] = useState<BrowseSection | null>(null);
  const kinds = folders.map((folder) => folder.kind);
  const world = folders[0]?.world;
  const multiple = folders.length > 1;
  const importFiles = useImportFiles(store, world);
  const { ref: dropRef, drag } = useFileDrop<HTMLDivElement>({
    onDrop: (paths) => importFiles.mutate(paths),
    disabled: locked !== undefined,
  });
  const pending = usePendingInstalls(store.id).filter(({ folder }) =>
    folders.some(
      (own) =>
        own.kind === folder.kind &&
        (own.world ?? null) === (folder.world ?? null),
    ),
  );
  const EmptyIcon = kindIcon[kinds[0] ?? 'mod'];

  const keyOf = (file: InstalledFile) => fileKey(file.folder, file.fileName);
  const updateOf = (file: InstalledFile) => updates.get(keyOf(file));
  const shown = list.filter(
    (file) =>
      (type === ALL || file.folder.kind === type) &&
      (!onlyUpdates || updateOf(file) !== undefined) &&
      (!onlyDisabled || !file.enabled) &&
      matchesQuery(search, file.name, file.fileName),
  );
  const shownPending =
    onlyUpdates || onlyDisabled
      ? []
      : pending.filter(
          (item) =>
            (type === ALL || item.folder.kind === type) &&
            matchesQuery(search, item.title),
        );
  const rows: Row[] = [
    ...shownPending.map((item) => ({ pending: item })),
    ...shown.map((file) => ({ file })),
  ];
  const chosen = shown.filter((file) => selected.has(keyOf(file)));
  const pendingFor = (files: InstalledFile[]): PendingUpdate[] =>
    files.flatMap((file) => {
      const update = updateOf(file);
      return update
        ? [
            {
              folder: file.folder,
              request: {
                provider: update.provider,
                projectId: update.projectId,
                versionId: update.versionId,
              },
            },
          ]
        : [];
    });
  const allUpdates = pendingFor(list);
  const chosenUpdates = pendingFor(chosen);
  const allChosen = shown.length > 0 && chosen.length === shown.length;
  const busy = bulk.isPending || updateAll.isPending;

  const clear = () => setSelected(new Set());
  const toggleOne = (file: InstalledFile, checked: boolean) =>
    setSelected((current) => {
      const next = new Set(current);
      if (checked) next.add(keyOf(file));
      else next.delete(keyOf(file));
      return next;
    });
  const toggleAll = (checked: boolean) =>
    setSelected(checked ? new Set(shown.map(keyOf)) : new Set());
  const runBulk = (action: BulkAction) =>
    bulk.mutate({ action, files: chosen }, { onSuccess: clear });
  const browse = () =>
    setBrowsing(
      kinds.find((kind) => kind === type) ?? (multiple ? BROWSE_ALL : kinds[0]),
    );

  const addContent = (
    <AddContentButton
      store={store}
      folders={folders}
      disabled={locked !== undefined}
      onBrowse={browse}
      onAddFiles={(paths) => importFiles.mutate(paths)}
    />
  );

  return (
    <div ref={dropRef} className="relative flex min-h-0 flex-1 flex-col gap-3">
      <DropOverlay
        active={drag !== null}
        title={m['app.content.drop.title']({ target: world ?? host.name })}
        description={m['app.content.drop.description']({
          count: String(drag?.count ?? 0),
        })}
      />
      <div className="flex flex-wrap items-center gap-2">
        {multiple && (
          <Tabs
            value={type}
            onValueChange={(next) => {
              setType(next as string);
              clear();
            }}
          >
            <TabsList variant="line" className="h-auto gap-6 p-0">
              <TabsTrigger value={ALL} className={TRIGGER}>
                {m['app.content.all']()}
                <Badge variant="ghost">{list.length}</Badge>
              </TabsTrigger>
              {kinds.map((kind) => (
                <TabsTrigger key={kind} value={kind} className={TRIGGER}>
                  {kindLabel[kind]()}
                  <Badge variant="ghost">
                    {list.filter((file) => file.folder.kind === kind).length}
                  </Badge>
                </TabsTrigger>
              ))}
            </TabsList>
          </Tabs>
        )}
        <div className="ml-auto flex items-center gap-2">
          {importFiles.isPending && (
            <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
              <Spinner />
              {m['app.content.importing']()}
            </span>
          )}
          {allUpdates.length > 0 && (
            <Button
              variant="secondary"
              size="sm"
              disabled={busy || locked !== undefined}
              onClick={() => updateAll.mutate(allUpdates)}
            >
              {updateAll.isPending ? (
                <Spinner data-icon="inline-start" />
              ) : (
                <ArrowCircleUpIcon data-icon="inline-start" />
              )}
              {m['app.content.update_all']({
                count: String(allUpdates.length),
              })}
            </Button>
          )}
          {addContent}
        </div>
      </div>
      {list.length > 0 && (
        <div className="flex min-h-8 flex-wrap items-center gap-2">
          <Checkbox
            checked={allChosen}
            disabled={locked !== undefined}
            indeterminate={chosen.length > 0 && !allChosen}
            aria-label={m['app.content.select_all']()}
            onCheckedChange={toggleAll}
            className="mx-3"
          />
          {chosen.length > 0 && locked === undefined ? (
            <SelectionBar
              count={chosen.length}
              busy={busy}
              updates={chosenUpdates.length}
              onEnable={() => runBulk('enable')}
              onDisable={() => runBulk('disable')}
              onUpdate={() =>
                updateAll.mutate(chosenUpdates, { onSuccess: clear })
              }
              onRemove={() => setConfirmingRemove(true)}
              onClear={clear}
            />
          ) : (
            <>
              <SearchInput
                value={search}
                onChange={setSearch}
                placeholder={m['app.content.filter']()}
                className="w-64"
              />
              <Toggle
                variant="outline"
                size="sm"
                pressed={onlyUpdates}
                onPressedChange={setOnlyUpdates}
              >
                <ArrowCircleUpIcon data-icon="inline-start" />
                {m['app.content.quick.updates']()}
              </Toggle>
              <Toggle
                variant="outline"
                size="sm"
                pressed={onlyDisabled}
                onPressedChange={setOnlyDisabled}
              >
                <PowerIcon data-icon="inline-start" />
                {m['app.content.quick.disabled']()}
              </Toggle>
            </>
          )}
        </div>
      )}
      {locked && (
        <Alert>
          <LockSimpleIcon />
          <AlertDescription>{locked}</AlertDescription>
        </Alert>
      )}
      <ErrorText error={updateAll.error ?? bulk.error} />
      <QueryState
        query={installed}
        isEmpty={(files) => files.length === 0 && pending.length === 0}
        pending={<Skeleton className="h-40" />}
        empty={
          <EmptyState
            className="flex-1"
            icon={<EmptyIcon />}
            title={m['app.content.empty_title']()}
            description={m['app.content.empty_description']()}
            action={addContent}
          />
        }
      >
        {() =>
          rows.length === 0 ? (
            <EmptyState
              icon={<MagnifyingGlassIcon />}
              title={m['app.content.no_match']()}
            />
          ) : (
            <VirtualList
              items={rows}
              getKey={(row) =>
                'pending' in row
                  ? `pending:${row.pending.key}`
                  : keyOf(row.file)
              }
              estimateSize={ROW_ESTIMATE}
              renderItem={(row) =>
                'pending' in row ? (
                  <PendingRow
                    item={row.pending}
                    showKind={multiple && type === ALL}
                  />
                ) : (
                  <ContentRow
                    host={host}
                    file={row.file}
                    selected={
                      locked === undefined && selected.has(keyOf(row.file))
                    }
                    onSelect={(checked) => toggleOne(row.file, checked)}
                    showKind={multiple && type === ALL}
                    update={updateOf(row.file)}
                    locked={locked !== undefined}
                  />
                )
              }
            />
          )
        }
      </QueryState>
      <ConfirmDialog
        open={confirmingRemove}
        onOpenChange={setConfirmingRemove}
        title={m['app.content.remove_selected_title']({
          count: String(chosen.length),
        })}
        description={m['app.content.remove_selected_description']({
          target: host.name,
        })}
        confirmLabel={m['app.content.remove']()}
        pending={bulk.isPending}
        error={bulk.error}
        onConfirm={() =>
          bulk.mutate(
            { action: 'remove', files: chosen },
            {
              onSuccess: () => {
                clear();
                setConfirmingRemove(false);
              },
            },
          )
        }
      />
      <BrowseDialog
        kinds={kinds}
        section={browsing}
        onSectionChange={setBrowsing}
        onClose={() => setBrowsing(null)}
        host={host}
        world={folders[0]?.world}
      />
    </div>
  );
}
