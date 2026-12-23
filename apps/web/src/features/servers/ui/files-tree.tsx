import {
  ArrowDownIcon,
  ArrowUpIcon,
  CaretRightIcon,
} from '@phosphor-icons/react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { cn } from 'cn';
import {
  type KeyboardEvent,
  type MouseEvent,
  type PointerEvent,
  type RefObject,
  useEffect,
  useId,
  useRef,
} from 'react';

import { ErrorText } from '@/components/error-text';
import { Spinner } from '@/components/ui/spinner';
import { formatBytes, formatMoment, formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import {
  extendSelection,
  NO_SELECTION,
  type Selection,
  selectAll,
  selectOnly,
  toggleSelected,
} from '../model/file-selection';
import {
  type FileNode,
  type FileSort,
  type FileSortKey,
  type TreeRow,
  treeNodes,
} from '../model/file-tree';
import { isWithin, parentPath } from '../model/files';
import { FileGlyph } from './files-icon';

const ROW = 28;
const INDENT = 16;
const TYPEAHEAD_MS = 700;
const COLUMNS =
  'grid grid-cols-[minmax(0,1fr)_6rem_9rem] items-center gap-3 px-2';

const columns: { key: FileSortKey; label: () => string }[] = [
  { key: 'name', label: m['app.servers.files.name'] },
  { key: 'size', label: m['app.servers.files.size'] },
  { key: 'modified', label: m['app.servers.files.modified'] },
];

export function FilesTree({
  treeRef,
  label,
  rows,
  compact,
  selection,
  onSelect,
  onOpen,
  onToggle,
  onDragStart,
  onCommand,
  loading,
  cut,
  dropZone,
  search,
  sort,
  onSort,
}: {
  treeRef: RefObject<HTMLDivElement | null>;
  label: string;
  rows: TreeRow[];
  compact: boolean;
  selection: Selection;
  onSelect: (selection: Selection) => void;
  onOpen: (file: FileNode) => void;
  onToggle: (folder: FileNode) => void;
  onDragStart: (event: PointerEvent, file: FileNode) => void;
  onCommand: (event: KeyboardEvent) => void;
  loading: (folder: string) => boolean;
  cut: string[] | null;
  dropZone: string | null;
  search: string;
  sort: FileSort;
  onSort: (key: FileSortKey) => void;
}) {
  const id = useId();
  const typed = useRef({ text: '', at: 0 });
  const nodes = treeNodes(rows);
  const order = nodes.map(({ path }) => path);
  const activeRow = rows.findIndex(
    (row) => 'node' in row && row.node.path === selection.active,
  );
  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => treeRef.current,
    estimateSize: () => ROW,
    overscan: 12,
  });

  useEffect(() => {
    if (activeRow !== -1) virtualizer.scrollToIndex(activeRow);
  }, [activeRow, virtualizer]);

  const nodeAt = (target: EventTarget) => {
    const path = (target as Element).closest<HTMLElement>('[data-path]')
      ?.dataset.path;
    return nodes.find((node) => node.path === path);
  };

  const activate = (node: FileNode) =>
    node.directory ? onToggle(node) : onOpen(node);

  const click = (event: MouseEvent) => {
    const node = nodeAt(event.target);
    if (!node) onSelect(NO_SELECTION);
    else if (event.shiftKey) {
      onSelect(extendSelection(selection, order, node.path));
    } else if (event.ctrlKey || event.metaKey) {
      onSelect(toggleSelected(selection, node.path));
    } else {
      onSelect(selectOnly(node.path));
      activate(node);
    }
  };

  const openMenu = () => {
    const row = treeRef.current?.querySelector('[data-active]');
    const target = row ?? treeRef.current;
    if (!target) return;
    const { left, bottom, top } = target.getBoundingClientRect();
    target.dispatchEvent(
      new window.MouseEvent('contextmenu', {
        bubbles: true,
        cancelable: true,
        clientX: left + 40,
        clientY: row ? bottom : top + 40,
      }),
    );
  };

  const typeAhead = (key: string) => {
    const now = Date.now();
    const fresh = now - typed.current.at > TYPEAHEAD_MS;
    const text = (fresh ? '' : typed.current.text) + key.toLowerCase();
    typed.current = { text, at: now };
    const from = Math.max(order.indexOf(selection.active ?? ''), 0);
    const start = text.length === 1 ? from + 1 : from;
    const match = [...nodes.slice(start), ...nodes.slice(0, start)].find(
      ({ name }) => name.toLowerCase().startsWith(text),
    );
    if (match) onSelect(selectOnly(match.path));
  };

  const keyDown = (event: KeyboardEvent) => {
    const ctrl = event.ctrlKey || event.metaKey;
    const index = order.indexOf(selection.active ?? '');
    const active = nodes[index];
    const page = Math.max(
      Math.floor((treeRef.current?.clientHeight ?? 0) / ROW) - 2,
      1,
    );
    const steps: Record<string, number> = {
      ArrowDown: index + 1,
      ArrowUp: index === -1 ? order.length - 1 : index - 1,
      PageDown: index + page,
      PageUp: index - page,
      Home: 0,
      End: order.length - 1,
    };

    if (event.key in steps && !event.altKey) {
      event.preventDefault();
      if (order.length === 0) return;
      const next =
        order[Math.min(Math.max(steps[event.key], 0), order.length - 1)];
      onSelect(
        event.shiftKey
          ? extendSelection(selection, order, next)
          : ctrl
            ? { ...selection, active: next }
            : selectOnly(next),
      );
      return;
    }
    if (
      event.key === 'ContextMenu' ||
      (event.shiftKey && event.key === 'F10')
    ) {
      event.preventDefault();
      openMenu();
      return;
    }
    if (ctrl && event.key.toLowerCase() === 'a') {
      event.preventDefault();
      onSelect(selectAll(selection, order));
      return;
    }
    if (
      active &&
      event.key === ' ' &&
      (ctrl || Date.now() - typed.current.at > TYPEAHEAD_MS)
    ) {
      event.preventDefault();
      onSelect(toggleSelected(selection, active.path));
      return;
    }
    if (active && event.key === 'Enter') {
      event.preventDefault();
      activate(active);
      return;
    }
    if (active && event.key === 'ArrowRight') {
      event.preventDefault();
      if (active.directory && !active.expanded) onToggle(active);
      else if (nodes[index + 1]?.depth > active.depth) {
        onSelect(selectOnly(order[index + 1]));
      }
      return;
    }
    if (active && event.key === 'ArrowLeft') {
      event.preventDefault();
      const parent = parentPath(active.path);
      if (active.expanded) onToggle(active);
      else if (parent) onSelect(selectOnly(parent));
      return;
    }
    if (event.key.length === 1 && !ctrl && !event.altKey) {
      event.preventDefault();
      typeAhead(event.key);
      return;
    }
    onCommand(event);
  };

  return (
    <>
      {!compact && (
        <div className={cn(COLUMNS, 'h-8 shrink-0 text-muted-foreground')}>
          {columns.map(({ key, label: column }) => (
            <button
              key={key}
              type="button"
              aria-pressed={sort.key === key}
              className="flex items-center gap-1 text-left outline-none hover:text-foreground focus-visible:text-foreground focus-visible:underline"
              onClick={() => onSort(key)}
            >
              {column()}
              {sort.key === key &&
                (sort.descending ? (
                  <ArrowDownIcon className="size-3" />
                ) : (
                  <ArrowUpIcon className="size-3" />
                ))}
            </button>
          ))}
        </div>
      )}
      <div
        ref={treeRef}
        role="tree"
        aria-label={label}
        aria-multiselectable
        aria-activedescendant={
          activeRow === -1 ? undefined : `${id}-${activeRow}`
        }
        tabIndex={0}
        className={cn(
          'group/tree min-h-0 flex-1 overflow-y-auto outline-none',
          dropZone === '' && 'bg-ember/10',
        )}
        onClick={click}
        onKeyDown={keyDown}
        onMouseDown={(event) => {
          if (!nodeAt(event.target)) return;
          event.preventDefault();
          treeRef.current?.focus();
        }}
        onPointerDown={(event) => {
          const node = nodeAt(event.target);
          if (node) onDragStart(event, node);
        }}
        onContextMenu={(event) => {
          const node = nodeAt(event.target);
          if (!node) onSelect(NO_SELECTION);
          else if (!selection.paths.has(node.path)) {
            onSelect(selectOnly(node.path));
          }
        }}
      >
        <div
          role="presentation"
          className="relative"
          style={{ height: virtualizer.getTotalSize() }}
        >
          {virtualizer.getVirtualItems().map(({ index, start }) => {
            const row = rows[index];
            const place = {
              height: ROW,
              transform: `translateY(${start}px)`,
            };
            if ('note' in row) {
              const { folder, depth, error } = row.note;
              return (
                <div
                  key={`note:${folder}`}
                  role="presentation"
                  data-drop-zone={folder}
                  className={cn(
                    'absolute inset-x-0 top-0 flex items-center text-muted-foreground',
                    inZone(folder, dropZone) && 'bg-ember/15',
                  )}
                  style={{
                    ...place,
                    paddingLeft: (compact ? 40 : 32) + depth * INDENT,
                  }}
                >
                  {error ? (
                    <ErrorText error={error} />
                  ) : (
                    m['app.servers.files.empty_folder']()
                  )}
                </div>
              );
            }
            const { node } = row;
            return (
              <FileRow
                key={node.path}
                id={`${id}-${index}`}
                node={node}
                compact={compact}
                selected={selection.paths.has(node.path)}
                active={index === activeRow}
                loading={node.expanded && loading(node.path)}
                faded={cut?.some((path) => isWithin(node.path, path)) ?? false}
                targeted={inZone(node.path, dropZone)}
                search={search}
                style={place}
              />
            );
          })}
        </div>
      </div>
    </>
  );
}

function inZone(path: string, zone: string | null): boolean {
  return zone !== null && zone !== '' && isWithin(path, zone);
}

function FileRow({
  id,
  node,
  compact,
  selected,
  active,
  loading,
  faded,
  targeted,
  search,
  style,
}: {
  id: string;
  node: FileNode;
  compact: boolean;
  selected: boolean;
  active: boolean;
  loading: boolean;
  faded: boolean;
  targeted: boolean;
  search: string;
  style: { height: number; transform: string };
}) {
  const { path, name, depth, directory, expanded, size, modified } = node;

  return (
    <div
      id={id}
      role="treeitem"
      aria-level={depth + 1}
      aria-selected={selected}
      aria-expanded={directory ? expanded : undefined}
      tabIndex={-1}
      data-path={path}
      data-active={active || undefined}
      data-drop-zone={directory ? path : parentPath(path)}
      title={compact ? path : undefined}
      style={style}
      className={cn(
        'absolute inset-x-0 top-0 outline-none',
        compact ? 'flex items-center pr-2 pl-4' : COLUMNS,
        targeted ? 'bg-ember/15' : selected ? 'bg-muted' : 'hover:bg-muted/50',
        active &&
          !selected &&
          'group-focus-visible/tree:ring-1 group-focus-visible/tree:ring-ring group-focus-visible/tree:ring-inset',
        faded && 'opacity-50',
      )}
    >
      <span
        className="flex min-w-0 items-center gap-1.5"
        style={{ paddingLeft: depth * INDENT }}
      >
        <span className="grid size-3 shrink-0 place-items-center text-muted-foreground">
          {loading ? (
            <Spinner className="size-3" />
          ) : (
            directory && (
              <CaretRightIcon
                className={cn(
                  'size-3 transition-transform duration-100 motion-reduce:transition-none',
                  expanded && 'rotate-90',
                )}
              />
            )
          )}
        </span>
        <FileGlyph name={name} directory={directory} expanded={expanded} />
        <span className="truncate">
          <Highlighted text={name} query={search} />
        </span>
      </span>
      {!compact && (
        <>
          <span className="truncate text-muted-foreground tabular-nums">
            {!directory && formatBytes(size)}
          </span>
          <span
            className="truncate text-muted-foreground"
            title={modified ? formatMoment(modified) : undefined}
          >
            {modified && formatRelative(modified)}
          </span>
        </>
      )}
    </div>
  );
}

function Highlighted({ text, query }: { text: string; query: string }) {
  const needle = query.trim().toLowerCase();
  const start = needle ? text.toLowerCase().indexOf(needle) : -1;
  if (start === -1) return text;
  const end = start + needle.length;
  return (
    <>
      {text.slice(0, start)}
      <mark className="bg-ember/35 text-inherit">{text.slice(start, end)}</mark>
      {text.slice(end)}
    </>
  );
}
