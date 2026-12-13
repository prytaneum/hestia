import { ArrowsLeftRightIcon, TruckIcon } from '@phosphor-icons/react';
import type { ReactNode } from 'react';

import type { RelocateMode } from '@/api/storage';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { errorMessage } from '@/lib/errors';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { type RelocateTarget, useRelocate, useStorageSize } from './queries';

export function RelocateDialog({
  target,
  onClose,
}: {
  target: RelocateTarget | null;
  onClose: () => void;
}) {
  const relocate = useRelocate();
  const size = useStorageSize(target !== null).data;

  const close = (open: boolean) => {
    if (open || relocate.isPending) return;
    relocate.reset();
    onClose();
  };

  const apply = (mode: RelocateMode) => {
    if (!target) return;
    relocate.mutate(
      { target, mode },
      {
        onSuccess: () => {
          relocate.reset();
          onClose();
        },
      },
    );
  };

  return (
    <Dialog open={target !== null} onOpenChange={close}>
      <DialogContent className="sm:max-w-md">
        {target && (
          <>
            <DialogHeader>
              <DialogTitle>
                {target.kind === 'reset'
                  ? m['app.storage.dialog.title_reset']()
                  : m['app.storage.dialog.title_change']()}
              </DialogTitle>
              <DialogDescription>
                {m['app.storage.dialog.description']()}
              </DialogDescription>
            </DialogHeader>

            <code
              className="truncate bg-muted px-2 py-1.5 font-mono"
              title={target.path}
            >
              {target.path}
            </code>

            <div className="grid gap-2">
              <ModeOption
                icon={<ArrowsLeftRightIcon className="size-5" />}
                title={m['app.storage.dialog.switch']()}
                hint={m['app.storage.dialog.switch_hint']()}
                disabled={relocate.isPending}
                onClick={() => apply('switch')}
              />
              <ModeOption
                icon={<TruckIcon className="size-5" />}
                title={m['app.storage.dialog.move']()}
                hint={
                  size === undefined
                    ? m['app.storage.dialog.move_hint']()
                    : m['app.storage.dialog.move_hint_size']({
                        size: formatBytes(size),
                      })
                }
                disabled={relocate.isPending}
                onClick={() => apply('move')}
              />
            </div>

            {relocate.isError && (
              <p className="text-destructive">{errorMessage(relocate.error)}</p>
            )}

            <DialogFooter>
              <DialogClose
                disabled={relocate.isPending}
                render={<Button variant="outline" />}
              >
                {m['app.storage.dialog.cancel']()}
              </DialogClose>
            </DialogFooter>
          </>
        )}
      </DialogContent>
    </Dialog>
  );
}

function ModeOption({
  icon,
  title,
  hint,
  disabled,
  onClick,
}: {
  icon: ReactNode;
  title: string;
  hint: string;
  disabled: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={onClick}
      className="flex items-start gap-3 border border-border p-3 text-left outline-none transition-colors hover:bg-muted focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50"
    >
      <span className="mt-0.5 text-muted-foreground">{icon}</span>
      <span className="flex flex-col gap-0.5">
        <span className="font-medium">{title}</span>
        <span className="text-muted-foreground">{hint}</span>
      </span>
    </button>
  );
}
