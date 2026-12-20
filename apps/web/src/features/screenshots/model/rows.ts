import type { Screenshot } from '@/api/screenshots';

import type { ScreenshotGroup } from './group';

export type GalleryRow =
  | { kind: 'header'; id: string; label: string; count: number }
  | { kind: 'tiles'; id: string; items: Screenshot[] };

export const screenshotKey = ({ instanceId, fileName }: Screenshot) =>
  `${instanceId}/${fileName}`;

export function galleryRows(
  groups: ScreenshotGroup[],
  columns: number,
): GalleryRow[] {
  return groups.flatMap(({ id, label, items }) => {
    const rows: GalleryRow[] =
      label === null
        ? []
        : [{ kind: 'header', id, label, count: items.length }];
    for (let start = 0; start < items.length; start += columns) {
      rows.push({
        kind: 'tiles',
        id: `${id}:${start}`,
        items: items.slice(start, start + columns),
      });
    }
    return rows;
  });
}
