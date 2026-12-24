import {
  ArrowCircleUpIcon,
  MagnifyingGlassIcon,
  ToggleLeftIcon,
  ToggleRightIcon,
  TrashIcon,
} from '@phosphor-icons/react';
import { useCallback, useRef, useState } from 'react';

import type { ContentKind, Folder } from '@/api/content';
import type { Action } from '@/components/action-items';
import { DropOverlay } from '@/components/drop-overlay';
import { EmptyState } from '@/components/empty-state';
import { ErrorText } from '@/components/error-text';
import { FilterChips, FilterMenu } from '@/components/filter-menu';
import { SectionedList } from '@/components/list/sectioned-list';
import { QueryState } from '@/components/query-state';
import { SearchInput } from '@/components/search-input';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { useFileDrop } from '@/hooks/use-file-drop';
import { useMinuteTick } from '@/hooks/use-minute-tick';
import { useShortcut } from '@/hooks/use-shortcut';
import { NO_SELECTION } from '@/lib/selection';
import { m } from '@/paraglide/messages.js';

import type { ContentHost } from '../model/host';
import { kindIcon, kindLabel } from '../model/kinds';
import {
  type ContentFilter,
  type ContentItem,
  contentItems,
  filterItems,
  filterOptions,
  isFile,
  isSettled,
  itemKey,
  pendingUpdates,
  sameFolder,
  searchItems,
} from '../model/list';
import {
  useImportFiles,
  useInstalled,
  useInstalledUpdates,
  useToggleMany,
  useUpdateInstalled,
} from '../queries/files';
import { usePendingInstalls } from '../queries/installs';
import { useSavedWorlds } from '../queries/saved-worlds';
import { BROWSE_ALL, BrowseDialog, type BrowseSection } from './browse-dialog';
import { AddContentButton } from './installed-list-add';
import { FileRow, type SharedActions } from './installed-list-file';
import { PendingRow } from './installed-list-pending';
import { RemoveItemsDialog } from './installed-list-remove';
import { SavedWorldRow } from './installed-list-world';

const REMOVE_KEY = 'Del';

export function ContentList({
  host,
  folders,
  locked,
  addActions,
}: {
  host: ContentHost;
  folders: Folder[];
  locked?: string;
  addActions?: Action[];
}) {
  useMinuteTick();
  const { store } = host;
  const isLocked = locked !== undefined;
  const installed = useInstalled(store, folders);
  const worlds = useSavedWorlds(store);
  const updates = useInstalledUpdates(
    store,
    folders,
    installed.data?.some((file) => file.source !== null) ?? false,
  );
  const pending = usePendingInstalls(store.id).filter(({ folder }) =>
    folders.some((own) => sameFolder(own, folder)),
  );
  const update = useUpdateInstalled(store);
  const toggle = useToggleMany(store);
  const world = folders[0]?.world;
  const importFiles = useImportFiles(store, world);

  const [search, setSearch] = useState('');
  const [filters, setFilters] = useState<ContentFilter[]>([]);
  const [selection, setSelection] = useState(NO_SELECTION);
  const [removing, setRemoving] = useState<{
    open: boolean;
    items: ContentItem[];
  }>({ open: false, items: [] });
  const [browsing, setBrowsing] = useState<BrowseSection | null>(null);
  const searchRef = useRef<HTMLInputElement>(null);
  useShortcut(
    'Ctrl+F',
    useCallback((event) => {
      event.preventDefault();
      searchRef.current?.select();
    }, []),
  );
  const { ref: dropRef, drag } = useFileDrop<HTMLDivElement>({
    onDrop: (paths) => importFiles.mutate(paths),
    disabled: isLocked,
  });

  const browsable = folders.map(({ kind }) => kind);
  const kinds: ContentKind[] = store.worlds
    ? [...browsable, 'world']
    : browsable;
  const EmptyIcon = kindIcon[kinds[0] ?? 'mod'];

  const items = contentItems(
    pending,
    installed.data ?? [],
    updates,
    worlds.data ?? [],
  );
  const found = searchItems(items, search);
  const shown = filterItems(found, filters);
  const options = filterOptions(found, kinds);
  const chosen = shown.filter(
    (item) => isSettled(item) && selection.ids.has(item.key),
  );
  const files = chosen.filter(isFile);
  const allUpdates = pendingUpdates(items.filter(isFile));
  const chosenUpdates = pendingUpdates(files);
  const busy = update.isPending || toggle.isPending;
  const sections = kinds
    .map((kind) => ({
      id: kind,
      label: kindLabel[kind](),
      items: shown.filter((item) => item.kind === kind),
    }))
    .filter((section) => section.items.length > 0);

  const askRemove = (targets: ContentItem[]) => {
    if (!isLocked && targets.length > 0) {
      setRemoving({ open: true, items: targets });
    }
  };
  const removeAction = (targets: ContentItem[]): Action => ({
    id: 'remove',
    label: m['app.content.remove'](),
    icon: TrashIcon,
    onSelect: () => askRemove(targets),
    disabled: isLocked || busy,
    destructive: true,
    shortcut: REMOVE_KEY,
  });
  const toggleAction = (enabled: boolean): Action[] => {
    const targets = files
      .map(({ file }) => file)
      .filter((file) => file.enabled !== enabled);
    if (targets.length === 0) return [];
    return [
      {
        id: enabled ? 'enable' : 'disable',
        label: enabled ? m['app.content.enable']() : m['app.content.disable'](),
        icon: enabled ? ToggleRightIcon : ToggleLeftIcon,
        onSelect: () => toggle.mutate({ files: targets, enabled }),
        disabled: isLocked || busy,
      },
    ];
  };
  const shared: SharedActions | undefined =
    chosen.length > 1
      ? {
          title: m['app.content.selected_count']({
            count: String(chosen.length),
          }),
          actions: [
            ...(chosenUpdates.length > 0
              ? [
                  {
                    id: 'update',
                    label: m['app.content.update'](),
                    icon: ArrowCircleUpIcon,
                    onSelect: () => update.mutate(chosenUpdates),
                    disabled: isLocked || busy,
                  },
                ]
              : []),
            ...toggleAction(true),
            ...toggleAction(false),
            removeAction(chosen),
          ],
        }
      : undefined;

  const browse = () =>
    setBrowsing(
      browsable.find((kind) => filters.includes(kind)) ??
        (browsable.length > 1 ? BROWSE_ALL : browsable[0]),
    );
  const addContent = (
    <AddContentButton
      store={store}
      folders={folders}
      actions={addActions}
      disabled={isLocked}
      onBrowse={browse}
      onAddFiles={(paths) => importFiles.mutate(paths)}
    />
  );
  const query = {
    data: installed.data && worlds.data,
    isPending: installed.isPending || worlds.isPending,
    error: installed.error ?? worlds.error,
  };

  return (
    <div ref={dropRef} className="relative flex min-h-0 flex-1 flex-col gap-3">
      <DropOverlay
        active={drag !== null}
        title={m['app.content.drop.title']({ target: world ?? host.name })}
        description={m['app.content.drop.description']({
          count: String(drag?.count ?? 0),
        })}
      />
      <div className="flex items-center gap-2">
        <SearchInput
          ref={searchRef}
          value={search}
          onChange={setSearch}
          placeholder={m['app.content.search']()}
          className="w-64"
        />
        {items.length > 0 && (
          <FilterMenu options={options} value={filters} onChange={setFilters} />
        )}
        <div className="ml-auto flex items-center gap-1">
          {importFiles.isPending && (
            <span className="flex items-center gap-1.5 px-2 text-xs text-muted-foreground">
              <Spinner />
              {m['app.content.importing']()}
            </span>
          )}
          {allUpdates.length > 0 && (
            <Button
              variant="ghost"
              className="text-muted-foreground"
              disabled={busy || isLocked}
              onClick={() => update.mutate(allUpdates)}
            >
              {update.isPending ? (
                <Spinner data-icon="inline-start" />
              ) : (
                <ArrowCircleUpIcon data-icon="inline-start" />
              )}
              {m['app.content.update_all']()}
            </Button>
          )}
          {addContent}
        </div>
      </div>
      <FilterChips
        options={options}
        value={filters}
        onChange={setFilters}
        shown={m['app.content.shown']({
          shown: shown.length,
          count: items.length,
        })}
      />
      {locked && <p className="text-xs text-muted-foreground">{locked}</p>}
      <ErrorText error={update.error} />
      <QueryState
        query={query}
        isEmpty={() => items.length === 0}
        pending={<Skeleton className="h-40" />}
        empty={
          <EmptyState
            className="flex-1"
            icon={<EmptyIcon />}
            title={m['app.content.empty_title']()}
            description={m['app.content.empty_description']()}
          />
        }
      >
        {() =>
          shown.length === 0 ? (
            <EmptyState
              className="flex-1"
              icon={<MagnifyingGlassIcon />}
              title={m['app.content.no_match']()}
              action={
                filters.length > 0 && (
                  <Button variant="outline" onClick={() => setFilters([])}>
                    {m['app.filter.clear']()}
                  </Button>
                )
              }
            />
          ) : (
            <SectionedList
              label={m['app.content.list']()}
              sections={sections}
              keyOf={itemKey}
              isSelectable={isSettled}
              multiple
              selection={selection}
              onSelect={setSelection}
              onRemove={() => askRemove(chosen)}
              renderRow={(item, row) => {
                if (item.type === 'pending') {
                  return <PendingRow item={item.pending} row={row} />;
                }
                const props = {
                  host,
                  row,
                  locked: isLocked,
                  shared: row['aria-selected'] ? shared : undefined,
                  remove: removeAction([item]),
                };
                return item.type === 'file' ? (
                  <FileRow
                    {...props}
                    item={item}
                    updating={
                      update.isPending &&
                      update.variables.some(
                        ({ request }) =>
                          request.projectId === item.update?.projectId,
                      )
                    }
                  />
                ) : (
                  store.worlds && (
                    <SavedWorldRow
                      {...props}
                      worlds={store.worlds}
                      item={item}
                    />
                  )
                );
              }}
            />
          )
        }
      </QueryState>
      <RemoveItemsDialog
        host={host}
        items={removing.items}
        open={removing.open}
        onClose={() => setRemoving((current) => ({ ...current, open: false }))}
        onRemoved={() => setSelection(NO_SELECTION)}
      />
      <BrowseDialog
        kinds={browsable}
        section={browsing}
        onSectionChange={setBrowsing}
        onClose={() => setBrowsing(null)}
        host={host}
        world={world}
      />
    </div>
  );
}
