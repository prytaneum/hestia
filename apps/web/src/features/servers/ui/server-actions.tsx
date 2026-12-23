import {
  CopyIcon,
  DotsThreeIcon,
  FolderOpenIcon,
  GearSixIcon,
  StackPlusIcon,
  TrashIcon,
} from '@phosphor-icons/react';
import { type ReactElement, useId, useState } from 'react';

import type { Remote } from '@/api/daemon';
import type { Server } from '@/api/server';
import { type Action, ActionItems } from '@/components/action-items';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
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
import { Label } from '@/components/ui/label';
import { useCopy } from '@/hooks/use-copy';
import { m } from '@/paraglide/messages.js';

import { serverAddress } from '../model/address';
import { isBusy, isPreparing } from '../model/status';
import { useBackupCount } from '../queries/backups';
import { useOpenServerFolder, useRemoveServer } from '../queries/servers';
import {
  duplicateStore,
  removeStore,
  settingsStore,
  useRemoveDialog,
} from '../store';

export function useServerActions(server: Server, remote: Remote) {
  const openFolder = useOpenServerFolder();
  const { copy } = useCopy();
  const folder: Action[] = remote.local
    ? [
        {
          id: 'open-folder',
          label: m['app.servers.action.open_folder'](),
          icon: FolderOpenIcon,
          onSelect: () => openFolder.mutate(server),
        },
      ]
    : [];

  return {
    general: [
      ...folder,
      {
        id: 'copy-address',
        label: m['app.servers.action.copy_address'](),
        icon: CopyIcon,
        onSelect: () => void copy(serverAddress(server, remote)),
      },
      {
        id: 'duplicate',
        label: m['app.action.duplicate'](),
        icon: StackPlusIcon,
        onSelect: () => duplicateStore.actions.open(server),
        disabled:
          isPreparing(server.status) ||
          server.status.state === 'stopping' ||
          remote.state !== 'connected',
      },
    ] satisfies Action[],
    settings: {
      id: 'settings',
      label: m['app.servers.action.settings'](),
      icon: GearSixIcon,
      onSelect: () => settingsStore.actions.open(server),
    } satisfies Action,
    remove: {
      id: 'remove',
      label: m['app.servers.action.delete'](),
      icon: TrashIcon,
      onSelect: () => removeStore.actions.open(server),
      disabled: isBusy(server.status) || remote.state !== 'connected',
      destructive: true,
    } satisfies Action,
  };
}

export function ServerActionsMenu({
  server,
  remote,
}: {
  server: Server;
  remote: Remote;
}) {
  const { general, remove } = useServerActions(server, remote);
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
          actions={[...general, remove]}
          item={DropdownMenuItem}
          separator={DropdownMenuSeparator}
        />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export function ServerContextMenu({
  server,
  remote,
  children,
}: {
  server: Server;
  remote: Remote;
  children: ReactElement;
}) {
  const { general, settings, remove } = useServerActions(server, remote);

  return (
    <ContextMenu>
      <ContextMenuTrigger render={children} />
      <ContextMenuContent className="w-44">
        <ActionItems
          actions={[...general, settings, remove]}
          item={ContextMenuItem}
          separator={ContextMenuSeparator}
        />
      </ContextMenuContent>
    </ContextMenu>
  );
}

export function RemoveServerDialog({ onRemoved }: { onRemoved?: () => void }) {
  const { isOpen, target, close } = useRemoveDialog();
  const remove = useRemoveServer();
  const [backups, setBackups] = useState(false);

  return (
    <ConfirmDialog
      open={isOpen}
      onOpenChange={(next) => {
        if (next) return;
        close();
        setBackups(false);
        remove.reset();
      }}
      pending={remove.isPending}
      error={remove.error}
      title={m['app.servers.remove.title']({ name: target?.name ?? '' })}
      description={m['app.servers.remove.description']()}
      confirmLabel={m['app.servers.action.delete']()}
      onConfirm={() => {
        if (!target) return;
        remove.mutate(
          { server: target, backups },
          {
            onSuccess: () => {
              close();
              setBackups(false);
              settingsStore.actions.close();
              onRemoved?.();
            },
          },
        );
      }}
    >
      {isOpen && target && (
        <RemoveBackups
          server={target}
          checked={backups}
          onChange={setBackups}
        />
      )}
    </ConfirmDialog>
  );
}

function RemoveBackups({
  server,
  checked,
  onChange,
}: {
  server: Server;
  checked: boolean;
  onChange: (checked: boolean) => void;
}) {
  const id = useId();
  const count = useBackupCount(server);
  if (count === 0) return null;
  return (
    <Label htmlFor={id} className="font-normal">
      <Checkbox
        id={id}
        checked={checked}
        onCheckedChange={(next) => onChange(next === true)}
      />
      {m['app.servers.remove.backups']({ count })}
    </Label>
  );
}
