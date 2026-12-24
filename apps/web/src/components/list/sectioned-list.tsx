import {
  defaultRangeExtractor,
  type Range,
  useVirtualizer,
} from '@tanstack/react-virtual';
import { cn } from 'cn';
import {
  type CSSProperties,
  Fragment,
  type KeyboardEvent,
  type MouseEvent,
  type ReactNode,
  useCallback,
  useEffect,
  useId,
  useMemo,
  useRef,
} from 'react';

import {
  extendSelection,
  NO_SELECTION,
  type Selection,
  selectAll,
  selectOnly,
  toggleSelected,
} from '@/lib/selection';

import { rowState } from './row-state';

const CONTROLS = 'a, button, [role=switch]';
const ROW = 44;
const HEADER = 32;

export interface ListSection<T> {
  id: string;
  label: string;
  count?: ReactNode;
  note?: ReactNode;
  items: T[];
}

export interface ListRowProps {
  id: string;
  role: 'option';
  'aria-selected': boolean;
  style: CSSProperties;
  className: string;
  onClick: (event: MouseEvent) => void;
  onContextMenu: () => void;
}

type Entry<T> = { section: ListSection<T> } | { item: T };

export function SectionedList<T>({
  label,
  sections,
  keyOf,
  isSelectable = () => true,
  multiple = false,
  selection,
  onSelect,
  onRemove,
  renderRow,
}: {
  label: string;
  sections: ListSection<T>[];
  keyOf: (item: T) => string;
  isSelectable?: (item: T) => boolean;
  multiple?: boolean;
  selection: Selection;
  onSelect: (selection: Selection) => void;
  onRemove?: () => void;
  renderRow: (item: T, row: ListRowProps) => ReactNode;
}) {
  const id = useId();
  const listRef = useRef<HTMLDivElement>(null);
  const entries = useMemo(
    () =>
      sections.flatMap((section): Entry<T>[] => [
        { section },
        ...section.items.map((item) => ({ item })),
      ]),
    [sections],
  );
  const order = sections.flatMap(({ items }) =>
    items.filter(isSelectable).map(keyOf),
  );
  const active = entries.findIndex(
    (entry) => 'item' in entry && keyOf(entry.item) === selection.active,
  );
  const headerOf = ({ startIndex }: Pick<Range, 'startIndex'>) => {
    let header = Math.min(startIndex, entries.length - 1);
    while (header > 0 && !('section' in entries[header])) header -= 1;
    return header;
  };
  const virtualizer = useVirtualizer({
    count: entries.length,
    getScrollElement: () => listRef.current,
    estimateSize: (index) => ('section' in entries[index] ? HEADER : ROW),
    getItemKey: useCallback(
      (index: number) => {
        const entry = entries[index];
        return 'section' in entry
          ? `section:${entry.section.id}`
          : keyOf(entry.item);
      },
      [entries, keyOf],
    ),
    scrollPaddingStart: HEADER,
    overscan: 8,
    rangeExtractor: (range) => [
      ...new Set([headerOf(range), ...defaultRangeExtractor(range)]),
    ],
  });
  const stuck = virtualizer.range ? headerOf(virtualizer.range) : 0;

  useEffect(() => {
    if (active !== -1) virtualizer.scrollToIndex(active);
  }, [active, virtualizer]);

  const pick = (key: string, event: MouseEvent) => {
    if (multiple && event.shiftKey) {
      onSelect(extendSelection(selection, order, key));
    } else if (multiple && (event.ctrlKey || event.metaKey)) {
      onSelect(toggleSelected(selection, key));
    } else if (!multiple && selection.ids.has(key)) {
      onSelect(NO_SELECTION);
    } else {
      onSelect(selectOnly(key));
    }
  };

  const keyDown = (event: KeyboardEvent) => {
    if (event.target !== event.currentTarget || order.length === 0) return;
    const index = order.indexOf(selection.active ?? '');
    const last = order.length - 1;
    const steps: Record<string, number> = {
      ArrowDown: index + 1,
      ArrowUp: index === -1 ? last : index - 1,
      Home: 0,
      End: last,
    };
    if (event.key in steps) {
      const next = order[Math.min(Math.max(steps[event.key], 0), last)];
      onSelect(
        multiple && event.shiftKey
          ? extendSelection(selection, order, next)
          : selectOnly(next),
      );
    } else if (!multiple) {
      return;
    } else if (event.key === 'a' && (event.ctrlKey || event.metaKey)) {
      onSelect(selectAll(selection, order));
    } else if (event.key === 'Escape' && selection.ids.size > 0) {
      onSelect(NO_SELECTION);
    } else if (event.key === 'Delete' && onRemove && selection.ids.size > 0) {
      onRemove();
    } else {
      return;
    }
    event.preventDefault();
  };

  return (
    <div
      ref={listRef}
      role="listbox"
      aria-label={label}
      aria-multiselectable={multiple || undefined}
      aria-activedescendant={active === -1 ? undefined : `${id}-${active}`}
      tabIndex={0}
      className="group/list min-h-0 flex-1 overflow-y-auto outline-none"
      onKeyDown={keyDown}
      onClick={(event) => {
        const target = event.target as Element;
        if (
          multiple &&
          event.currentTarget.contains(target) &&
          !target.closest('[role=option]')
        ) {
          onSelect(NO_SELECTION);
        }
      }}
    >
      <div
        role="presentation"
        className="relative"
        style={{ height: virtualizer.getTotalSize() }}
      >
        {virtualizer.getVirtualItems().map(({ index, key, start }) => {
          const entry = entries[index];
          if ('section' in entry) {
            const { section } = entry;
            const pinned = index === stuck;
            return (
              <div
                key={key}
                role="presentation"
                style={{
                  height: HEADER,
                  transform: pinned ? undefined : `translateY(${start}px)`,
                }}
                className={cn(
                  'inset-x-0 top-0 flex items-center gap-2 bg-background px-2 text-[11px] font-semibold text-muted-foreground',
                  pinned ? 'sticky z-10' : 'absolute',
                )}
              >
                {section.label}
                <span className="font-medium tabular-nums">
                  {section.count ?? section.items.length}
                </span>
                {section.note && (
                  <span className="ml-auto font-normal">{section.note}</span>
                )}
              </div>
            );
          }
          const itemKey = keyOf(entry.item);
          const selected = selection.ids.has(itemKey);
          const selectable = isSelectable(entry.item);
          return (
            <Fragment key={key}>
              {renderRow(entry.item, {
                id: `${id}-${index}`,
                role: 'option',
                'aria-selected': selected,
                style: { height: ROW, transform: `translateY(${start}px)` },
                className: cn(
                  'absolute inset-x-0 top-0 px-2 text-xs',
                  selectable && rowState(selected),
                  index === active &&
                    'group-focus-visible/list:ring-1 group-focus-visible/list:ring-ring group-focus-visible/list:ring-inset',
                ),
                onClick: (event) => {
                  const target = event.target as Element;
                  if (
                    selectable &&
                    event.currentTarget.contains(target) &&
                    !target.closest(CONTROLS)
                  ) {
                    pick(itemKey, event);
                  }
                },
                onContextMenu: () => {
                  if (multiple && selectable && !selected) {
                    onSelect(selectOnly(itemKey));
                  }
                },
              })}
            </Fragment>
          );
        })}
      </div>
    </div>
  );
}
