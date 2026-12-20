import { type Screenshot, screenshotsApi } from '@/api/screenshots';
import { ActionItems } from '@/components/action-items';
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from '@/components/ui/context-menu';
import { formatRelative } from '@/lib/format';

import { useScreenshotActions } from './screenshot-actions';
import { ScreenshotImage } from './screenshot-image';

export function GalleryTile({
  screenshot,
  caption,
  onView,
}: {
  screenshot: Screenshot;
  caption: string;
  onView: () => void;
}) {
  const actions = useScreenshotActions(screenshot);

  return (
    <ContextMenu>
      <ContextMenuTrigger
        render={
          <button
            type="button"
            title={screenshot.fileName}
            onClick={onView}
            className="group flex min-w-0 flex-col overflow-hidden border border-border bg-card text-left outline-none transition-colors hover:border-ember/40 focus-visible:ring-1 focus-visible:ring-ring"
          />
        }
      >
        <span className="aspect-video w-full border-b border-border">
          <ScreenshotImage
            src={screenshotsApi.thumbnailUrl(screenshot)}
            alt={screenshot.fileName}
            className="object-cover"
          />
        </span>
        <span className="flex w-full items-center gap-2 px-2 py-1.5 text-[11px]">
          <span className="min-w-0 flex-1 truncate">{caption}</span>
          <span className="shrink-0 text-muted-foreground">
            {formatRelative(screenshot.takenAt)}
          </span>
        </span>
      </ContextMenuTrigger>
      <ContextMenuContent className="w-44">
        <ActionItems
          actions={actions}
          item={ContextMenuItem}
          separator={ContextMenuSeparator}
        />
      </ContextMenuContent>
    </ContextMenu>
  );
}
