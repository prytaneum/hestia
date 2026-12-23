import { useSelector } from '@tanstack/react-form';
import { useNavigate } from '@tanstack/react-router';
import { useState } from 'react';

import { ErrorText } from '@/components/error-text';
import { useAppForm } from '@/components/form/use-app-form';
import { TilePreview } from '@/components/tile-preview';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTitle } from '@/components/ui/dialog';
import { FieldError } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';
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
import { useMissingKey } from '../queries/content';
import { useCreatePlan } from '../queries/create-plan';
import { useCreateServer } from '../queries/servers';
import { ReviewStep } from './create-review';
import { SetupStep } from './create-setup';
import { SoftwareStep } from './create-software';
import { StepTrail } from './create-steps';
import { SoftwareIcon } from './software-icon';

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
  const missingKey = useMissingKey(plan.remote, pack);
  const ready =
    plan.available &&
    !missingKey &&
    isNameValid(plan.name) &&
    (step === 'software' || isPortValid(values.port)) &&
    (!last || values.eula);

  return (
    <form
      className="grid min-h-0 grid-cols-[16rem_minmax(0,1fr)]"
      onSubmit={(event) => {
        event.preventDefault();
        void form.handleSubmit();
      }}
    >
      <div className="flex min-h-0 flex-col items-center justify-center gap-4 border-r border-border bg-background px-6 py-8">
        <TilePreview
          subject={{
            name: plan.name,
            meta: (pack
              ? [software?.name, pack.gameVersion]
              : [software?.name, gameVersion]
            )
              .filter(Boolean)
              .join(' · '),
          }}
        >
          <SoftwareIcon
            software={software?.id ?? ''}
            size="full"
            className="ring-0"
          />
        </TilePreview>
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
      </div>

      <div className="flex min-h-0 min-w-0 flex-col">
        <div className="flex h-11 shrink-0 items-center gap-4 border-b border-border pr-12 pl-5">
          <DialogTitle>{m['app.servers.new']()}</DialogTitle>
          <StepTrail steps={steps} index={index} />
        </div>

        <div className="flex min-h-108 flex-1 flex-col gap-6 overflow-y-auto p-5">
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
          {missingKey && <FieldError>{missingKey}</FieldError>}
          <ErrorText error={create.error} />
        </div>

        <div className="flex shrink-0 items-center gap-2 border-t border-border px-5 py-3">
          {index > 0 && (
            <Button
              type="button"
              variant="ghost"
              disabled={create.isPending}
              onClick={() => {
                create.reset();
                setIndex(index - 1);
              }}
            >
              {m['app.action.back']()}
            </Button>
          )}
          <Button
            type="button"
            variant="outline"
            className="ml-auto"
            onClick={onClose}
          >
            {m['app.action.cancel']()}
          </Button>
          <Button
            type="submit"
            variant="ember"
            disabled={!ready || create.isPending}
          >
            {create.isPending && <Spinner data-icon="inline-start" />}
            {last ? m['app.servers.create.submit']() : m['app.action.next']()}
          </Button>
        </div>
      </div>
    </form>
  );
}
