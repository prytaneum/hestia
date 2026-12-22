import { type ReactNode, useState } from 'react';

import { ConfirmDialog } from '@/components/confirm-dialog';
import {
  SidebarDialog,
  type SidebarDialogItem,
} from '@/components/sidebar-dialog';
import { m } from '@/paraglide/messages.js';

export function SettingsDialog<Item extends SidebarDialogItem<string>>({
  open,
  onClose,
  title,
  description,
  root,
  items,
  active,
  onSelect,
  children,
}: {
  open: boolean;
  onClose: () => void;
  title: string;
  description: string;
  root: string;
  items: readonly Item[];
  active: string;
  onSelect: (id: string) => void;
  children: (item: Item, onDirtyChange: (dirty: boolean) => void) => ReactNode;
}) {
  const [dirty, setDirty] = useState(false);
  const [pending, setPending] = useState<(() => void) | null>(null);

  const guard = (action: () => void) => {
    if (dirty) setPending(() => action);
    else action();
  };

  return (
    <>
      <SidebarDialog
        open={open}
        onClose={() => guard(onClose)}
        title={title}
        description={description}
        root={root}
        items={items}
        active={active}
        onSelect={(next) => {
          if (next !== active) guard(() => onSelect(next));
        }}
      >
        {(item) => children(item, setDirty)}
      </SidebarDialog>
      <ConfirmDialog
        open={pending !== null}
        onOpenChange={(next) => {
          if (!next) setPending(null);
        }}
        title={m['app.unsaved.title']()}
        description={m['app.unsaved.description']()}
        confirmLabel={m['app.action.discard']()}
        onConfirm={() => {
          pending?.();
          setPending(null);
        }}
      />
    </>
  );
}
