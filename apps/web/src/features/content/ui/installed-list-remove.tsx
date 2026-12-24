import { ConfirmDialog } from '@/components/confirm-dialog';
import { m } from '@/paraglide/messages.js';

import type { ContentHost } from '../model/host';
import { type ContentItem, isFile, isWorld } from '../model/list';
import { useRemoveItems } from '../queries/files';

export function RemoveItemsDialog({
  host,
  items,
  open,
  onClose,
  onRemoved,
}: {
  host: ContentHost;
  items: ContentItem[];
  open: boolean;
  onClose: () => void;
  onRemoved: () => void;
}) {
  const remove = useRemoveItems(host.store);
  const files = items.filter(isFile).map(({ file }) => file);
  const worlds = items.filter(isWorld).map(({ world }) => world);
  const [name] = [...files, ...worlds].map((item) => item.name);
  const [world] = worlds;

  const title =
    items.length > 1
      ? m['app.content.remove_selected_title']({ count: String(items.length) })
      : m['app.content.remove_title']({ name: name ?? '' });
  const description =
    items.length > 1
      ? m['app.content.remove_selected_description']({ target: host.name })
      : !world
        ? m['app.content.remove_description']({ target: host.name })
        : world.active
          ? m['app.content.worlds.remove_active_description']()
          : m['app.content.worlds.remove_saved_description']();

  return (
    <ConfirmDialog
      open={open}
      onOpenChange={(next) => {
        if (next) return;
        onClose();
        remove.reset();
      }}
      title={title}
      description={description}
      confirmLabel={m['app.content.remove']()}
      pending={remove.isPending}
      error={remove.error}
      onConfirm={() =>
        remove.mutate(
          { files, worlds },
          {
            onSuccess: () => {
              onClose();
              onRemoved();
            },
          },
        )
      }
    />
  );
}
