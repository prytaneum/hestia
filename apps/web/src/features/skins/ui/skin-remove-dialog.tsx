import { ConfirmDialog } from '@/components/confirm-dialog';
import { m } from '@/paraglide/messages.js';

import { skinName } from '../model/labels';
import { useRemoveSkin } from '../queries/wardrobe';
import { useSkinDialog } from '../store';

export function RemoveSkinDialog() {
  const { isOpen, dialog, close } = useSkinDialog();
  const remove = useRemoveSkin();
  if (dialog?.kind !== 'remove') return null;

  return (
    <ConfirmDialog
      open={isOpen}
      onOpenChange={(open) => {
        if (open) return;
        close();
        remove.reset();
      }}
      pending={remove.isPending}
      error={remove.error}
      title={m['app.skins.remove.title']({ name: skinName(dialog.skin) })}
      description={m['app.skins.remove.description']()}
      confirmLabel={m['app.action.remove']()}
      onConfirm={() => remove.mutate(dialog.skin, { onSuccess: close })}
    />
  );
}
