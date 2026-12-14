import { ArrowDownIcon } from '@phosphor-icons/react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { cn } from 'cn';
import { type HTMLAttributes, useEffect, useRef, useState } from 'react';

import { Button } from '@/components/ui/button';

export interface LogRow {
  text: string;
  className?: string;
}

const FOLLOW_SLACK = 8;

export function LogView({
  rows,
  latestLabel,
  className,
  ...rest
}: {
  rows: LogRow[];
  latestLabel: string;
  className?: string;
} & HTMLAttributes<HTMLDivElement>) {
  const parentRef = useRef<HTMLDivElement>(null);
  const [following, setFollowing] = useState(true);

  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 16,
    overscan: 24,
  });

  const jumpToEnd = () => {
    if (rows.length > 0) {
      virtualizer.scrollToIndex(rows.length - 1, { align: 'end' });
    }
  };

  useEffect(() => {
    if (!following || rows.length === 0) return;
    const frame = requestAnimationFrame(() =>
      virtualizer.scrollToIndex(rows.length - 1, { align: 'end' }),
    );
    return () => cancelAnimationFrame(frame);
  }, [following, rows.length, virtualizer]);

  return (
    <div className="relative flex min-h-0 flex-1 flex-col">
      <div
        ref={parentRef}
        onScroll={() => {
          const element = parentRef.current;
          if (!element) return;
          setFollowing(
            element.scrollHeight - element.scrollTop - element.clientHeight <
              FOLLOW_SLACK,
          );
        }}
        className={cn(
          'min-h-0 flex-1 overflow-y-auto border border-border bg-card p-3 font-mono text-[11px] text-muted-foreground select-text',
          className,
        )}
        {...rest}
      >
        <div
          className="relative w-full"
          style={{ height: virtualizer.getTotalSize() }}
        >
          {virtualizer.getVirtualItems().map((item) => (
            <div
              key={item.key}
              data-index={item.index}
              ref={virtualizer.measureElement}
              className={cn(
                'absolute top-0 left-0 w-full wrap-break-word whitespace-pre-wrap',
                rows[item.index].className,
              )}
              style={{ transform: `translateY(${item.start}px)` }}
            >
              {rows[item.index].text}
            </div>
          ))}
        </div>
      </div>
      {!following && (
        <Button
          size="sm"
          variant="secondary"
          className="absolute right-4 bottom-4 shadow-md"
          onClick={jumpToEnd}
        >
          <ArrowDownIcon data-icon="inline-start" />
          {latestLabel}
        </Button>
      )}
    </div>
  );
}
