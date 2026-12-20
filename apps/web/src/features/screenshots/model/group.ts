import type { Screenshot } from '@/api/screenshots';
import { formatDate } from '@/lib/format';
import { enumParam } from '@/lib/search-param';

export const GROUP_BY = ['day', 'instance', 'none'] as const;

export type GroupBy = (typeof GROUP_BY)[number];

export const DEFAULT_GROUP_BY: GroupBy = 'day';

export const groupByParam = enumParam(GROUP_BY, DEFAULT_GROUP_BY);

export interface ScreenshotGroup {
  id: string;
  label: string | null;
  items: Screenshot[];
}

export function groupScreenshots(
  screenshots: Screenshot[],
  by: GroupBy,
  instanceName: (id: string) => string,
): ScreenshotGroup[] {
  if (by === 'none') return [{ id: 'all', label: null, items: screenshots }];

  const groups = new Map<string, ScreenshotGroup>();
  for (const screenshot of screenshots) {
    const id =
      by === 'day'
        ? new Date(screenshot.takenAt).toDateString()
        : screenshot.instanceId;
    const group = groups.get(id);
    if (group) {
      group.items.push(screenshot);
    } else {
      groups.set(id, {
        id,
        label:
          by === 'day'
            ? formatDate(screenshot.takenAt)
            : instanceName(screenshot.instanceId),
        items: [screenshot],
      });
    }
  }
  return [...groups.values()];
}
