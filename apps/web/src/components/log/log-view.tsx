import { Button as LineButton } from '@base-ui/react/button';
import { ArrowDownIcon } from '@phosphor-icons/react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { cn } from 'cn';
import { type ReactNode, useEffect, useRef, useState } from 'react';

import { Highlighted } from '@/components/highlighted';
import { Button } from '@/components/ui/button';
import type { LogLevel, LogRow, LogTone } from '@/lib/log-lines';
import { m } from '@/paraglide/messages.js';

const FOLLOW_SLACK = 8;

const levelClass: Record<LogLevel, string | undefined> = {
  info: undefined,
  warn: 'text-warning',
  error: 'text-destructive',
};

const toneClass: Record<LogTone, string> = {
  command: 'font-medium text-foreground',
  note: 'text-ember',
};

export interface LogPosition {
  at: 'start' | 'end' | number;
}

const END: LogPosition = { at: 'end' };

export function LogView({
  label,
  rows,
  query = '',
  position = END,
  live = true,
  className,
  onPick,
}: {
  label: string;
  rows: LogRow[];
  query?: string;
  position?: LogPosition;
  live?: boolean;
  className?: string;
  onPick?: (row: LogRow) => void;
}) {
  const parentRef = useRef<HTMLDivElement>(null);
  const latest = useRef(rows);
  const top = useRef(0);
  const [following, setFollowing] = useState(position.at === 'end');
  const [seen, setSeen] = useState(-1);
  const [settled, setSettled] = useState(position);
  if (settled !== position) {
    setSettled(position);
    setFollowing(position.at === 'end');
    if (position.at !== 'end') setSeen(rows.at(-1)?.id ?? -1);
  }
  const fresh = following ? 0 : countAfter(rows, seen);

  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 18,
    overscan: 24,
  });

  useEffect(() => {
    latest.current = rows;
  });

  useEffect(() => {
    if (position.at === 'end') return;
    const all = latest.current;
    const index =
      position.at === 'start'
        ? 0
        : all.findIndex(({ id }) => id === position.at);
    virtualizer.scrollToIndex(Math.max(index, 0), {
      align: position.at === 'start' ? 'start' : 'center',
    });
  }, [position, virtualizer]);

  useEffect(() => {
    if (!following || rows.length === 0) return;
    const frame = requestAnimationFrame(() =>
      virtualizer.scrollToIndex(rows.length - 1, { align: 'end' }),
    );
    return () => cancelAnimationFrame(frame);
  }, [following, rows, virtualizer]);

  const onScroll = () => {
    const element = parentRef.current;
    if (!element) return;
    const { scrollTop, scrollHeight, clientHeight } = element;
    const upward = scrollTop < top.current;
    top.current = scrollTop;
    if (scrollHeight - scrollTop - clientHeight < FOLLOW_SLACK) {
      setFollowing(true);
    } else if (upward && following) {
      setSeen(rows.at(-1)?.id ?? -1);
      setFollowing(false);
    }
  };

  return (
    <div className="relative flex min-h-0 flex-1 flex-col">
      <div
        ref={parentRef}
        role="log"
        aria-label={label}
        onScroll={onScroll}
        className={cn(
          'min-h-0 flex-1 overflow-y-auto py-3 font-mono text-xs leading-[1.5] text-foreground/85 outline-none select-text focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-inset',
          className,
        )}
      >
        <div
          className="relative w-full"
          style={{ height: virtualizer.getTotalSize() }}
        >
          {virtualizer.getVirtualItems().map((item) => {
            const row = rows[item.index];
            return (
              <div
                key={item.key}
                data-index={item.index}
                ref={virtualizer.measureElement}
                className={cn(
                  'absolute top-0 left-0 w-full wrap-anywhere whitespace-pre-wrap',
                  row.tone ? toneClass[row.tone] : levelClass[row.level],
                  row.id === position.at && 'bg-muted',
                )}
                style={{ transform: `translateY(${item.start}px)` }}
              >
                {onPick ? (
                  <PickableLine onPick={() => onPick(row)}>
                    <LineText row={row} query={query} />
                  </PickableLine>
                ) : (
                  <div className="px-3">
                    <LineText row={row} query={query} />
                  </div>
                )}
              </div>
            );
          })}
        </div>
      </div>
      {live && !following && rows.length > 0 && (
        <Button
          size="xs"
          variant="secondary"
          className="absolute bottom-2 left-1/2 -translate-x-1/2 shadow-md"
          onClick={() => setFollowing(true)}
        >
          <ArrowDownIcon data-icon="inline-start" />
          {fresh > 0
            ? m['app.log.new_lines']({ count: fresh })
            : m['app.log.latest']()}
        </Button>
      )}
    </div>
  );
}

function PickableLine({
  onPick,
  children,
}: {
  onPick: () => void;
  children: ReactNode;
}) {
  return (
    <LineButton
      nativeButton={false}
      render={<div />}
      title={m['app.log.show']()}
      className="cursor-pointer px-3 outline-none select-text hover:bg-muted/60 focus-visible:bg-muted/60"
      onClick={() => {
        if (getSelection()?.isCollapsed !== false) onPick();
      }}
    >
      {children}
    </LineButton>
  );
}

function LineText({ row, query }: { row: LogRow; query: string }) {
  if (row.lead === 0 || row.level !== 'info') {
    return <Highlighted text={row.text || ' '} query={query} />;
  }
  return (
    <>
      <span className="text-muted-foreground/60">
        <Highlighted text={row.text.slice(0, row.lead)} query={query} />
      </span>
      <Highlighted text={row.text.slice(row.lead)} query={query} />
    </>
  );
}

function countAfter(rows: LogRow[], id: number): number {
  let index = rows.length;
  while (index > 0 && rows[index - 1].id > id) index -= 1;
  return rows.length - index;
}
