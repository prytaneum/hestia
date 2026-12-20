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
import { useLoader } from '../queries/catalog';
import { useUpdateInstance } from '../queries/instances';
import { VersionList } from './version-list';
import { LoaderVersionField } from './version-loader-field';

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
      <DialogContent className="flex h-[36rem] max-h-[calc(100dvh-2rem)] flex-col sm:max-w-lg">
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
  const hasVersions = useLoader(instance.loader)?.hasVersions;
  const form = useAppForm({
    defaultValues: {
      gameVersion: instance.gameVersion,
      loaderVersion: instance.loaderVersion,
    },
    onSubmit: ({ value }) =>
      update.mutate(instanceUpdate(instance, value), { onSuccess: onDone }),
  });
  const unchanged = useSelector(form.store, (state) => state.isDefaultValue);
  const version = useSelector(form.store, (state) => state.values.gameVersion);

  return (
    <form
      className="flex min-h-0 flex-1 flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        void form.handleSubmit();
      }}
    >
      <form.Field name="gameVersion">
        {(field) => (
          <VersionList
            loader={instance.loader}
            value={field.state.value}
            onChange={(next) => {
              field.handleChange(next);
              form.setFieldValue(
                'loaderVersion',
                next === instance.gameVersion ? instance.loaderVersion : null,
              );
            }}
          />
        )}
      </form.Field>
      {hasVersions && (
        <form.Field name="loaderVersion">
          {(field) => (
            <LoaderVersionField
              id="change-loader-version"
              loader={instance.loader}
              game={version}
              value={field.state.value}
              onChange={field.handleChange}
            />
          )}
        </form.Field>
      )}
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
