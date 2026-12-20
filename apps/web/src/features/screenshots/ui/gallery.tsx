import { useVirtualizer } from '@tanstack/react-virtual';
import { useCallback, useMemo, useState } from 'react';

import type { Screenshot } from '@/api/screenshots';

import type { ScreenshotGroup } from '../model/group';
import { galleryRows, screenshotKey } from '../model/rows';
import { GalleryTile } from './gallery-tile';
import { GalleryViewer } from './gallery-viewer';
import { RemoveScreenshotDialog } from './screenshot-actions';

const MIN_TILE_WIDTH = 224;
const GAP = 12;
const HEADER_HEIGHT = 36;
const CAPTION_HEIGHT = 34;
const ASPECT = 9 / 16;
const OVERSCAN = 3;

export function Gallery({
  groups,
  instanceName,
}: {
  groups: ScreenshotGroup[];
  instanceName: (id: string) => string;
}) {
  const [scroller, setScroller] = useState<HTMLDivElement | null>(null);
  const [width, setWidth] = useState(0);
  const [viewing, setViewing] = useState<string | null>(null);

  const measure = useCallback((element: HTMLDivElement | null) => {
    setScroller(element);
    if (!element) return;
    const observer = new ResizeObserver(() => setWidth(element.clientWidth));
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  const columns = Math.max(
    1,
    Math.floor((width + GAP) / (MIN_TILE_WIDTH + GAP)),
  );
  const tileHeight =
    ((width - GAP * (columns - 1)) / columns) * ASPECT + CAPTION_HEIGHT;
  const rows = useMemo(() => galleryRows(groups, columns), [groups, columns]);
  const ordered = useMemo(
    () => groups.flatMap((group) => group.items),
    [groups],
  );

  const virtualizer = useVirtualizer({
    count: width > 0 ? rows.length : 0,
    getScrollElement: () => scroller,
    estimateSize: () => tileHeight + GAP,
    getItemKey: (index) => rows[index].id,
    overscan: OVERSCAN,
  });

  const view = (screenshot: Screenshot) =>
    setViewing(screenshotKey(screenshot));

  return (
    <div ref={measure} className="-mr-2 min-h-0 flex-1 overflow-y-auto pr-2">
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
              className="absolute top-0 left-0 w-full"
              style={{ transform: `translateY(${item.start}px)` }}
            >
              {row.kind === 'header' ? (
                <h2
                  className="flex items-center gap-2 text-xs font-medium"
                  style={{ height: HEADER_HEIGHT }}
                >
                  {row.label}
                  <span className="font-mono text-muted-foreground">
                    {row.count}
                  </span>
                </h2>
              ) : (
                <div
                  className="grid"
                  style={{
                    gap: GAP,
                    paddingBottom: GAP,
                    gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))`,
                  }}
                >
                  {row.items.map((screenshot) => (
                    <GalleryTile
                      key={screenshotKey(screenshot)}
                      screenshot={screenshot}
                      caption={instanceName(screenshot.instanceId)}
                      onView={() => view(screenshot)}
                    />
                  ))}
                </div>
              )}
            </div>
          );
        })}
      </div>
      <GalleryViewer
        screenshots={ordered}
        viewing={viewing}
        instanceName={instanceName}
        onView={view}
        onClose={() => setViewing(null)}
      />
      <RemoveScreenshotDialog />
    </div>
  );
}
