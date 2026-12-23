import {
  DotsThreeIcon,
  ExportIcon,
  FolderOpenIcon,
  GearSixIcon,
  StackPlusIcon,
  TrashIcon,
  WrenchIcon,
} from '@phosphor-icons/react';
import type { ReactElement } from 'react';

import type { Instance } from '@/api/instance';
import { type Action, ActionItems } from '@/components/action-items';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { Button } from '@/components/ui/button';
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from '@/components/ui/context-menu';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { m } from '@/paraglide/messages.js';

import { isBusy } from '../model/status';
import { useOpenInstanceFolder, useRemoveInstance } from '../queries/instances';
import { useInstanceStatus, useRepairInstance } from '../queries/session';
import {
  duplicateStore,
  exportStore,
  removeStore,
  settingsStore,
  useRemoveDialog,
} from '../store';

export function useInstanceActions(instance: Instance) {
  const busy = isBusy(useInstanceStatus(instance.id));
  const openFolder = useOpenInstanceFolder();
  const repair = useRepairInstance();

  return {
    openFolder: {
      id: 'open-folder',
      label: m['app.instances.action.open_folder'](),
      icon: FolderOpenIcon,
      onSelect: () => openFolder.mutate(instance.id),
    },
    settings: {
      id: 'settings',
      label: m['app.instances.action.settings'](),
      icon: GearSixIcon,
      onSelect: () => settingsStore.actions.open(instance.id),
    },
    duplicate: {
      id: 'duplicate',
      label: m['app.action.duplicate'](),
      icon: StackPlusIcon,
      onSelect: () => duplicateStore.actions.open(instance),
      disabled: busy,
    },
    export: {
      id: 'export',
      label: m['app.instances.action.export'](),
      icon: ExportIcon,
      onSelect: () => exportStore.actions.open(instance),
      disabled: busy,
    },
    repair: {
      id: 'repair',
      label: m['app.instances.action.repair'](),
      icon: WrenchIcon,
      onSelect: () => repair.mutate(instance.id),
      disabled: busy,
    },
    remove: {
      id: 'remove',
      label: m['app.instances.action.remove'](),
      icon: TrashIcon,
      onSelect: () => removeStore.actions.open(instance),
      disabled: busy,
      destructive: true,
    },
  } satisfies Record<string, Action>;
}

export function InstanceActionsMenu({ instance }: { instance: Instance }) {
  const actions = useInstanceActions(instance);
  const label = m['app.action.more']();

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="outline"
            size="icon"
            aria-label={label}
            title={label}
          />
        }
      >
        <DotsThreeIcon weight="bold" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-44">
        <ActionItems
          actions={[
            actions.openFolder,
            actions.duplicate,
            actions.export,
            actions.repair,
            actions.remove,
          ]}
          item={DropdownMenuItem}
          separator={DropdownMenuSeparator}
        />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export function InstanceContextMenu({
  instance,
  children,
}: {
  instance: Instance;
  children: ReactElement;
}) {
  const actions = useInstanceActions(instance);

  return (
    <ContextMenu>
      <ContextMenuTrigger render={children} />
      <ContextMenuContent className="w-44">
        <ActionItems
          actions={[
            actions.openFolder,
            actions.settings,
            actions.duplicate,
            actions.export,
            actions.repair,
            actions.remove,
          ]}
          item={ContextMenuItem}
          separator={ContextMenuSeparator}
        />
      </ContextMenuContent>
    </ContextMenu>
  );
}

export function RemoveInstanceDialog({
  onRemoved,
}: {
  onRemoved?: () => void;
}) {
  const { isOpen, target, close } = useRemoveDialog();
  const remove = useRemoveInstance();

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
      title={m['app.instances.remove.title']({ name: target?.name ?? '' })}
      description={m['app.instances.remove.description']()}
      confirmLabel={m['app.instances.action.remove']()}
      onConfirm={() => {
        if (!target) return;
        remove.mutate(target, {
          onSuccess: () => {
            close();
            settingsStore.actions.close();
            onRemoved?.();
          },
        });
      }}
    />
  );
}
