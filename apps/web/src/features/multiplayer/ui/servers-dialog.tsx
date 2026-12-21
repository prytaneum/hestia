import type { SavedServer } from '@/api/multiplayer';
import { ErrorText } from '@/components/error-text';
import { useAppForm } from '@/components/form/use-app-form';
import { OptionSelect } from '@/components/option-select';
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
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { m } from '@/paraglide/messages.js';

import {
  policyOptions,
  serverFormSchema,
  serverFormValues,
} from '../model/server-form';
import { useSaveServer } from '../queries/servers';
import { useEditDialog } from '../store';

export function ServerDialog({ instanceId }: { instanceId: string }) {
  const { isOpen, target: server, close } = useEditDialog();

  return (
    <Dialog open={isOpen} onOpenChange={(next) => !next && close()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {server
              ? m['app.multiplayer.form.edit_title']()
              : m['app.multiplayer.add']()}
          </DialogTitle>
          <DialogDescription>
            {m['app.multiplayer.form.description']()}
          </DialogDescription>
        </DialogHeader>
        <ServerForm
          key={server?.address ?? ''}
          instanceId={instanceId}
          server={server}
          onSaved={close}
        />
      </DialogContent>
    </Dialog>
  );
}

function ServerForm({
  instanceId,
  server,
  onSaved,
}: {
  instanceId: string;
  server: SavedServer | null;
  onSaved: () => void;
}) {
  const save = useSaveServer(instanceId, server);
  const form = useAppForm({
    defaultValues: serverFormValues(server),
    validators: { onChange: serverFormSchema },
    listeners: {
      onChange: () => {
        if (save.isError) save.reset();
      },
    },
    onSubmit: ({ value }) =>
      save.mutate(serverFormSchema.parse(value), { onSuccess: onSaved }),
  });

  return (
    <form
      className="grid gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        void form.handleSubmit();
      }}
    >
      <FieldGroup className="gap-4">
        <form.AppField name="name">
          {(field) => (
            <field.TextField
              id="server-name"
              label={m['app.multiplayer.form.name']()}
              autoFocus
            />
          )}
        </form.AppField>
        <form.AppField name="address">
          {(field) => (
            <field.TextField
              id="server-address"
              label={m['app.multiplayer.form.address']()}
              placeholder="play.example.com"
              mono
            />
          )}
        </form.AppField>
        <form.Field name="resourcePacks">
          {(field) => (
            <Field>
              <FieldLabel htmlFor="server-resource-packs">
                {m['app.multiplayer.form.resource_packs']()}
              </FieldLabel>
              <OptionSelect
                id="server-resource-packs"
                className="w-full"
                options={policyOptions()}
                value={field.state.value}
                onChange={field.handleChange}
              />
            </Field>
          )}
        </form.Field>
      </FieldGroup>
      <ErrorText error={save.error} />
      <DialogFooter>
        <DialogClose render={<Button variant="outline" />}>
          {m['app.action.cancel']()}
        </DialogClose>
        <Button type="submit" disabled={save.isPending}>
          {server ? m['app.action.save']() : m['app.multiplayer.add']()}
        </Button>
      </DialogFooter>
    </form>
  );
}
