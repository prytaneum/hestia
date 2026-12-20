import { useSelector } from '@tanstack/react-form';
import { useNavigate } from '@tanstack/react-router';
import { useState } from 'react';

import { ErrorText } from '@/components/error-text';
import { useAppForm } from '@/components/form/use-app-form';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTitle } from '@/components/ui/dialog';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

import { createFormDefaults, newInstance } from '../model/create-form';
import { resolveVersion } from '../model/version';
import { useGameVersions, useLoaderName } from '../queries/catalog';
import { useCreateInstance } from '../queries/instances';
import { LoaderPicker } from './version-create-loader';
import { CreateStage } from './version-create-stage';
import { VersionFields } from './version-fields';

export function CreateDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="overflow-hidden p-0 sm:max-w-3xl">
        <CreateForm onClose={() => onOpenChange(false)} />
      </DialogContent>
    </Dialog>
  );
}

function CreateForm({ onClose }: { onClose: () => void }) {
  const create = useCreateInstance();
  const navigate = useNavigate();
  const [defaultValues] = useState(createFormDefaults);

  const form = useAppForm({
    defaultValues,
    onSubmit: ({ value }) => {
      if (!version || create.isPending) return;
      create.mutate(newInstance(value, version), {
        onSuccess: (instance) => {
          onClose();
          navigate({
            to: '/instances/$instanceId',
            params: { instanceId: instance.id },
          });
        },
      });
    },
  });
  const values = useSelector(form.store, (state) => state.values);
  const versions = useGameVersions(values.loader).data;
  const version = resolveVersion(versions, values.gameVersion);
  const loaderName = useLoaderName(values.loader);

  return (
    <form
      className="grid min-h-0 grid-cols-[16rem_minmax(0,1fr)]"
      onSubmit={(event) => {
        event.preventDefault();
        void form.handleSubmit();
      }}
    >
      <CreateStage
        icon={values.icon}
        subject={{
          name: values.name.trim() || version,
          meta: version ? `${loaderName} · ${version}` : loaderName,
        }}
        onIcon={(icon) => form.setFieldValue('icon', icon)}
      >
        <form.AppField name="name">
          {(field) => (
            <field.TextField
              id="create-name"
              autoFocus
              label={m['app.instances.create.name_label']()}
              placeholder={version}
            />
          )}
        </form.AppField>
      </CreateStage>

      <div className="flex min-h-0 min-w-0 flex-col">
        <div className="flex h-11 shrink-0 items-center border-b border-border px-5">
          <DialogTitle>{m['app.instances.new']()}</DialogTitle>
        </div>

        <div className="flex flex-1 flex-col gap-6 p-5">
          <LoaderPicker
            value={values.loader}
            onChange={(loader) => {
              form.setFieldValue('loader', loader);
              form.setFieldValue('loaderVersion', null);
            }}
          />
          <VersionFields
            loader={values.loader}
            game={version}
            loaderVersion={values.loaderVersion}
            onGame={(next) => {
              form.setFieldValue('gameVersion', next);
              form.setFieldValue('loaderVersion', null);
            }}
            onLoaderVersion={(next) =>
              form.setFieldValue('loaderVersion', next)
            }
          />
          <ErrorText error={create.error} />
        </div>

        <div className="flex shrink-0 items-center gap-2 border-t border-border px-5 py-3">
          <p className="mr-auto text-xs text-muted-foreground">
            {m['app.instances.create.download_note']()}
          </p>
          <Button type="button" variant="outline" onClick={onClose}>
            {m['app.action.cancel']()}
          </Button>
          <Button
            type="submit"
            variant="ember"
            disabled={!version || create.isPending}
          >
            {create.isPending && <Spinner data-icon="inline-start" />}
            {m['app.instances.create.submit']()}
          </Button>
        </div>
      </div>
    </form>
  );
}
