import { useVirtualizer } from '@tanstack/react-virtual';
import { cn } from 'cn';
import { type ReactNode, useEffect, useRef } from 'react';

const OVERSCAN = 6;
const END_THRESHOLD = 4;

export function VirtualList<T>({
  items,
  getKey,
  estimateSize,
  renderItem,
  onEndReached,
  footer,
  className,
}: {
  items: T[];
  getKey: (item: T) => string;
  estimateSize: number;
  renderItem: (item: T) => ReactNode;
  onEndReached?: () => void;
  footer?: ReactNode;
  className?: string;
}) {
  const parentRef = useRef<HTMLDivElement>(null);
  const virtualizer = useVirtualizer({
    count: items.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => estimateSize,
    getItemKey: (index) => getKey(items[index]),
    overscan: OVERSCAN,
  });
  const virtualItems = virtualizer.getVirtualItems();
  const last = virtualItems.at(-1)?.index ?? -1;

  useEffect(() => {
    if (
      onEndReached &&
      items.length > 0 &&
      last >= items.length - END_THRESHOLD
    ) {
      onEndReached();
    }
  }, [last, items.length, onEndReached]);

  return (
    <div
      ref={parentRef}
      className={cn('-mr-2 min-h-0 flex-1 overflow-y-auto pr-2', className)}
    >
      <div
        className="relative w-full border border-border"
        style={{ height: virtualizer.getTotalSize() }}
      >
        {virtualItems.map((item) => (
          <div
            key={item.key}
            data-index={item.index}
            ref={virtualizer.measureElement}
            className={cn(
              'absolute top-0 left-0 w-full',
              item.index < items.length - 1 && 'border-b border-border',
            )}
            style={{ transform: `translateY(${item.start}px)` }}
          >
            {renderItem(items[item.index])}
          </div>
        ))}
      </div>
      {footer}
    </div>
  );
}
