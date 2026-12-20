import { useSelector } from '@tanstack/react-form';

import type { Instance } from '@/api/instance';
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
import { m } from '@/paraglide/messages.js';

import { instanceUpdate } from '../model/update';
import { useUpdateInstance } from '../queries/instances';
import { VersionFields } from './version-fields';

export function ChangeVersionDialog({
  instance,
  open,
  onOpenChange,
}: {
  instance: Instance;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{m['app.instances.change_version.title']()}</DialogTitle>
          <DialogDescription>
            {m['app.instances.change_version.description']()}
          </DialogDescription>
        </DialogHeader>
        <ChangeVersionForm
          instance={instance}
          onDone={() => onOpenChange(false)}
        />
      </DialogContent>
    </Dialog>
  );
}

function ChangeVersionForm({
  instance,
  onDone,
}: {
  instance: Instance;
  onDone: () => void;
}) {
  const update = useUpdateInstance(instance.id);
  const form = useAppForm({
    defaultValues: {
      gameVersion: instance.gameVersion,
      loaderVersion: instance.loaderVersion,
    },
    onSubmit: ({ value }) =>
      update.mutate(instanceUpdate(instance, value), { onSuccess: onDone }),
  });
  const unchanged = useSelector(form.store, (state) => state.isDefaultValue);
  const values = useSelector(form.store, (state) => state.values);

  return (
    <form
      className="flex flex-col gap-6"
      onSubmit={(event) => {
        event.preventDefault();
        void form.handleSubmit();
      }}
    >
      <VersionFields
        loader={instance.loader}
        game={values.gameVersion}
        loaderVersion={values.loaderVersion}
        onGame={(next) => {
          form.setFieldValue('gameVersion', next);
          form.setFieldValue(
            'loaderVersion',
            next === instance.gameVersion ? instance.loaderVersion : null,
          );
        }}
        onLoaderVersion={(next) => form.setFieldValue('loaderVersion', next)}
      />
      <ErrorText error={update.error} />
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="outline" />}>
          {m['app.action.cancel']()}
        </DialogClose>
        <Button type="submit" disabled={unchanged || update.isPending}>
          {m['app.instances.change_version.submit']()}
        </Button>
      </DialogFooter>
    </form>
  );
}
