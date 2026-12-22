import { ConfirmDialog } from '@/components/confirm-dialog';
import { m } from '@/paraglide/messages.js';

import { useDisconnectRemote } from '../queries/remotes';

export function DisconnectDialog({
  name,
  open,
  onOpenChange,
}: {
  name: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const disconnect = useDisconnectRemote();

  return (
    <ConfirmDialog
      open={open}
      onOpenChange={(next) => {
        onOpenChange(next);
        if (!next) disconnect.reset();
      }}
      title={m['app.daemon.disconnect.title']({ name })}
      description={m['app.daemon.disconnect.description']()}
      confirmLabel={m['app.daemon.disconnect.submit']()}
      pending={disconnect.isPending}
      error={disconnect.error}
      onConfirm={() =>
        disconnect.mutate(name, { onSuccess: () => onOpenChange(false) })
      }
    />
  );
}
