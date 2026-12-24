import { useSelector } from '@tanstack/react-form';
import { useNavigate } from '@tanstack/react-router';
import { useState } from 'react';

import { ErrorText } from '@/components/error-text';
import { useAppForm } from '@/components/form/use-app-form';
import { Dialog, DialogContent } from '@/components/ui/dialog';
import { KeyNotice } from '@/features/content';
import { m } from '@/paraglide/messages.js';

import {
  CREATE_STEPS,
  type CreateStep,
  createFormDefaults,
  createRequest,
  isNameValid,
  isPortValid,
  PACK_STEPS,
  packDefaults,
} from '../model/create-form';
import type { PackChoice } from '../model/pack';
import { useMissingPackKey } from '../queries/content';
import { useCreatePlan } from '../queries/create-plan';
import { useCreateServer } from '../queries/servers';
import { CreateLayout } from './create-layout';
import { ReviewStep } from './create-review';
import { SetupStep } from './create-setup';
import { SoftwareStep } from './create-software';

export function CreateDialog({
  pack,
  open,
  onOpenChange,
}: {
  pack: PackChoice | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="overflow-hidden p-0 sm:max-w-3xl">
        <CreateForm pack={pack} onClose={() => onOpenChange(false)} />
      </DialogContent>
    </Dialog>
  );
}

function CreateForm({
  pack,
  onClose,
}: {
  pack: PackChoice | null;
  onClose: () => void;
}) {
  const steps: readonly CreateStep[] = pack ? PACK_STEPS : CREATE_STEPS;
  const create = useCreateServer();
  const navigate = useNavigate();
  const [index, setIndex] = useState(0);
  const step = steps[index];
  const last = index === steps.length - 1;

  const form = useAppForm({
    defaultValues: pack ? packDefaults(pack) : createFormDefaults,
    onSubmit: ({ value }) => {
      if (!ready || create.isPending) return;
      if (!last) {
        setIndex(index + 1);
        return;
      }
      create.mutate(
        {
          remote: plan.remote,
          request: createRequest(
            value,
            { ...plan, software: software?.id ?? value.software },
            pack,
          ),
        },
        {
          onSuccess: ({ remote, id }) => {
            onClose();
            navigate({
              to: '/servers/$remote/$serverId',
              params: { remote, serverId: id },
            });
          },
        },
      );
    },
  });
  const values = useSelector(form.store, (state) => state.values);
  const plan = useCreatePlan(values, pack);
  const { software, gameVersion } = plan;
  const missingKey = useMissingPackKey(plan.remote, pack);
  const ready =
    plan.available &&
    !missingKey &&
    isNameValid(plan.name) &&
    (step === 'software' || isPortValid(values.port)) &&
    (!last || values.eula);

  return (
    <CreateLayout
      title={m['app.servers.new']()}
      steps={steps}
      step={step}
      subject={{
        name: plan.name,
        meta: (pack
          ? [software?.name, pack.gameVersion]
          : [software?.name, gameVersion]
        )
          .filter(Boolean)
          .join(' · '),
      }}
      software={software?.id ?? ''}
      name={
        <form.AppField
          name="name"
          validators={{
            onChange: ({ value }) =>
              isNameValid(value.trim() || plan.name)
                ? undefined
                : { message: m['errors.server.invalid_name']() },
          }}
        >
          {(field) => (
            <field.TextField
              id="server-create-name"
              autoFocus
              label={m['app.servers.create.name_label']()}
              placeholder={plan.name}
            />
          )}
        </form.AppField>
      }
      submitLabel={m['app.servers.create.submit']()}
      ready={ready}
      pending={create.isPending}
      onBack={() => {
        create.reset();
        setIndex(index - 1);
      }}
      onClose={onClose}
      onSubmit={() => void form.handleSubmit()}
    >
      {step === 'software' && (
        <SoftwareStep
          plan={plan}
          onSoftware={(next) => {
            form.setFieldValue('software', next);
            form.setFieldValue('softwareVersion', null);
          }}
          onGame={(next) => {
            form.setFieldValue('gameVersion', next);
            form.setFieldValue('softwareVersion', null);
          }}
          onSoftwareVersion={(next) =>
            form.setFieldValue('softwareVersion', next)
          }
        />
      )}
      {step === 'setup' && (
        <SetupStep
          plan={plan}
          port={values.port}
          onRemote={(next) => {
            form.setFieldValue('software', software?.id ?? '');
            form.setFieldValue('gameVersion', gameVersion);
            form.setFieldValue('remote', next);
          }}
          onMemory={(next) => form.setFieldValue('memoryMax', next)}
          onPort={(next) => form.setFieldValue('port', next)}
        />
      )}
      {step === 'create' && (
        <ReviewStep
          plan={plan}
          pack={pack}
          port={values.port}
          eula={values.eula}
          onEula={(next) => form.setFieldValue('eula', next)}
        />
      )}
      {missingKey && <KeyNotice catalog={plan.remote} provider={missingKey} />}
      <ErrorText error={create.error} />
    </CreateLayout>
  );
}
