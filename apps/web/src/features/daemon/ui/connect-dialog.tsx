import { ErrorText } from '@/components/error-text';
import { useAppForm } from '@/components/form/use-app-form';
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
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

import { connectFormDefaults, connectFormSchema } from '../model/connect-form';
import { useConnectRemote } from '../queries/remotes';

const PAIR_COMMAND = 'hestia pair';

export function ConnectDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>{m['app.daemon.connect.title']()}</DialogTitle>
          <DialogDescription>
            {m['app.daemon.connect.description']()}
          </DialogDescription>
        </DialogHeader>
        <ConnectForm onDone={() => onOpenChange(false)} />
      </DialogContent>
    </Dialog>
  );
}

function ConnectForm({ onDone }: { onDone: () => void }) {
  const connect = useConnectRemote();
  const form = useAppForm({
    defaultValues: connectFormDefaults,
    validators: { onChange: connectFormSchema },
    listeners: {
      onChange: () => {
        if (connect.isError) connect.reset();
      },
    },
    onSubmit: ({ value }) =>
      connect.mutate(connectFormSchema.parse(value), { onSuccess: onDone }),
  });

  return (
    <form
      className="flex flex-col gap-5"
      onSubmit={(event) => {
        event.preventDefault();
        void form.handleSubmit();
      }}
    >
      <code className="border border-border bg-muted/50 px-3 py-2 font-mono text-xs select-text">
        {PAIR_COMMAND}
      </code>
      <form.AppField name="name">
        {(field) => (
          <field.TextField
            id="remote-name"
            autoFocus
            label={m['app.daemon.connect.name_label']()}
            placeholder="home-server"
          />
        )}
      </form.AppField>
      <form.AppField name="address">
        {(field) => (
          <field.TextField
            id="remote-address"
            mono
            label={m['app.daemon.connect.address_label']()}
            placeholder="192.168.1.10"
          />
        )}
      </form.AppField>
      <form.AppField name="token">
        {(field) => (
          <field.TextField
            id="remote-token"
            mono
            label={m['app.daemon.connect.token_label']()}
            description={m['app.daemon.connect.token_hint']()}
          />
        )}
      </form.AppField>
      <ErrorText error={connect.error} />
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="outline" />}>
          {m['app.action.cancel']()}
        </DialogClose>
        <Button type="submit" variant="ember" disabled={connect.isPending}>
          {connect.isPending && <Spinner data-icon="inline-start" />}
          {m['app.daemon.connect.submit']()}
        </Button>
      </DialogFooter>
    </form>
  );
}
