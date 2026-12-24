import {
  ExportIcon,
  FolderOpenIcon,
  GearSixIcon,
  StackPlusIcon,
  TrashIcon,
  WrenchIcon,
} from '@phosphor-icons/react';
import type { ReactElement } from 'react';

import type { Instance } from '@/api/instance';
import { ActionContextMenu } from '@/components/action-context-menu';
import type { Action } from '@/components/action-items';
import { ActionMenu } from '@/components/action-menu';
import { ConfirmDialog } from '@/components/confirm-dialog';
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

  return (
    <ActionMenu
      variant="outline"
      actions={[
        actions.openFolder,
        actions.duplicate,
        actions.export,
        actions.repair,
        actions.remove,
      ]}
    />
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
    <ActionContextMenu
      actions={[
        actions.openFolder,
        actions.settings,
        actions.duplicate,
        actions.export,
        actions.repair,
        actions.remove,
      ]}
    >
      {children}
    </ActionContextMenu>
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
