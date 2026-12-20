import { CopyIcon, FolderOpenIcon, TrashIcon } from '@phosphor-icons/react';

import type { Screenshot } from '@/api/screenshots';
import type { Action } from '@/components/action-items';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { m } from '@/paraglide/messages.js';

import {
  useCopyScreenshot,
  useRemoveScreenshot,
  useRevealScreenshot,
} from '../queries/screenshots';
import { removeStore, useRemoveDialog } from '../store';

export function useScreenshotActions(screenshot: Screenshot): Action[] {
  const copy = useCopyScreenshot();
  const reveal = useRevealScreenshot();

  return [
    {
      id: 'copy',
      label: m['app.screenshots.action.copy'](),
      icon: CopyIcon,
      onSelect: () => copy.mutate(screenshot),
      disabled: copy.isPending,
    },
    {
      id: 'reveal',
      label: m['app.screenshots.action.reveal'](),
      icon: FolderOpenIcon,
      onSelect: () => reveal.mutate(screenshot),
    },
    {
      id: 'remove',
      label: m['app.screenshots.action.remove'](),
      icon: TrashIcon,
      onSelect: () => removeStore.actions.open(screenshot),
      destructive: true,
    },
  ];
}

export function RemoveScreenshotDialog() {
  const { isOpen, target, close } = useRemoveDialog();
  const remove = useRemoveScreenshot();

  return (
    <ConfirmDialog
      open={isOpen}
      onOpenChange={(next) => {
        if (next) return;
        close();
        remove.reset();
      }}
      pending={remove.isPending}
      error={remove.error}
      title={m['app.screenshots.remove.title']()}
      description={m['app.screenshots.remove.description']({
        name: target?.fileName ?? '',
      })}
      confirmLabel={m['app.screenshots.action.remove']()}
      onConfirm={() => {
        if (target) remove.mutate(target, { onSuccess: close });
      }}
    />
  );
}
