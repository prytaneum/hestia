import { CaretLeftIcon, CaretRightIcon, CubeIcon } from '@phosphor-icons/react';
import { useSelector } from '@tanstack/react-form';
import { useNavigate } from '@tanstack/react-router';
import { cn } from 'cn';
import { useState } from 'react';

import type { LoaderInfo } from '@/api/instance';
import { ErrorText } from '@/components/error-text';
import { useAppForm } from '@/components/form/use-app-form';
import { QueryState } from '@/components/query-state';
import { StepDots } from '@/components/step-dots';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { m } from '@/paraglide/messages.js';

import { createFormDefaults, createFormSchema } from '../model/create-form';
import { findLoader, loaderSummary } from '../model/loader';
import { useLoaders } from '../queries/catalog';
import { useCreateInstance } from '../queries/instances';
import { VersionList } from './version-list';
import { LoaderVersionField } from './version-loader-field';

export function CreateDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="flex h-[40rem] max-h-[calc(100dvh-2rem)] flex-col sm:max-w-2xl">
        <CreateForm onClose={() => onOpenChange(false)} />
      </DialogContent>
    </Dialog>
  );
}

function CreateForm({ onClose }: { onClose: () => void }) {
  const [step, setStep] = useState<Step>('loader');
  const loaders = useLoaders();
  const create = useCreateInstance();
  const navigate = useNavigate();
  const index = STEPS.indexOf(step);

  const form = useAppForm({
    defaultValues: createFormDefaults,
    validators: { onSubmit: createFormSchema },
    onSubmit: ({ value }) =>
      create.mutate(createFormSchema.parse(value), {
        onSuccess: (instance) => {
          onClose();
          navigate({
            to: '/instances/$instanceId',
            params: { instanceId: instance.id },
          });
        },
      }),
  });
  const version = useSelector(form.store, (state) => state.values.gameVersion);
  const loader = useSelector(form.store, (state) => state.values.loader);
  const hasVersions = findLoader(loaders.data, loader)?.hasVersions;

  return (
    <>
      <DialogHeader>
        <DialogTitle className="flex items-center gap-2">
          <CubeIcon className="size-4.5 text-muted-foreground" />
          {m['app.instances.new']()}
        </DialogTitle>
        <DialogDescription>{stepHint[step]()}</DialogDescription>
      </DialogHeader>

      <form
        className="flex min-h-0 flex-1 flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          if (step === 'details') return void form.handleSubmit();
          if (step === 'version' && !version) return;
          setStep(STEPS[index + 1]);
        }}
      >
        <div className="-m-1 flex min-h-0 flex-1 flex-col overflow-y-auto p-1">
          {step === 'loader' && (
            <form.Field name="loader">
              {(field) => (
                <QueryState query={loaders}>
                  {(list) => (
                    <div className="grid gap-2">
                      {list.map((info) => (
                        <LoaderOption
                          key={info.id}
                          loader={info}
                          selected={info.id === field.state.value}
                          onSelect={() => {
                            field.handleChange(info.id);
                            form.setFieldValue('gameVersion', '');
                            form.setFieldValue('loaderVersion', null);
                          }}
                        />
                      ))}
                    </div>
                  )}
                </QueryState>
              )}
            </form.Field>
          )}
          {step === 'version' && (
            <form.Field name="gameVersion">
              {(field) => (
                <VersionList
                  loader={loader}
                  value={field.state.value}
                  onChange={(next) => {
                    field.handleChange(next);
                    form.setFieldValue('loaderVersion', null);
                  }}
                />
              )}
            </form.Field>
          )}
          {step === 'details' && (
            <FieldGroup>
              <form.AppField name="name">
                {(field) => (
                  <field.TextField
                    id="create-name"
                    autoFocus
                    label={m['app.instances.create.name_label']()}
                    description={m['app.instances.create.name_hint']()}
                    placeholder={version}
                  />
                )}
              </form.AppField>
              {hasVersions && (
                <form.Field name="loaderVersion">
                  {(field) => (
                    <LoaderVersionField
                      id="create-loader-version"
                      loader={loader}
                      game={version}
                      value={field.state.value}
                      onChange={field.handleChange}
                    />
                  )}
                </form.Field>
              )}
            </FieldGroup>
          )}
        </div>

        <ErrorText error={create.error} />

        <DialogFooter className="items-center">
          <StepDots steps={STEPS} active={index} className="mr-auto" />
          {index === 0 ? (
            <Button type="button" variant="outline" onClick={onClose}>
              {m['app.action.cancel']()}
            </Button>
          ) : (
            <Button
              type="button"
              variant="outline"
              onClick={() => setStep(STEPS[index - 1])}
            >
              <CaretLeftIcon data-icon="inline-start" />
              {m['app.action.back']()}
            </Button>
          )}
          <Button
            type="submit"
            variant="ember"
            disabled={
              (step === 'version' && !version) ||
              (step === 'details' && create.isPending)
            }
          >
            {step === 'details' ? (
              m['app.instances.create.submit']()
            ) : (
              <>
                {m['app.action.next']()}
                <CaretRightIcon data-icon="inline-end" />
              </>
            )}
          </Button>
        </DialogFooter>
      </form>
    </>
  );
}

function LoaderOption({
  loader,
  selected,
  onSelect,
}: {
  loader: LoaderInfo;
  selected: boolean;
  onSelect: () => void;
}) {
  const summary = loaderSummary(loader.id);

  return (
    <button
      type="button"
      aria-pressed={selected}
      onClick={onSelect}
      className={cn(
        'flex flex-col items-start gap-0.5 p-3 text-left ring-1 transition-colors outline-none focus-visible:ring-ring',
        selected
          ? 'bg-muted ring-ember'
          : 'ring-border hover:bg-muted/60 hover:ring-foreground/20',
      )}
    >
      <span className="text-sm font-medium">{loader.name}</span>
      {summary && (
        <span className="text-xs text-muted-foreground">{summary}</span>
      )}
    </button>
  );
}

const STEPS = ['loader', 'version', 'details'] as const;

type Step = (typeof STEPS)[number];

const stepHint: Record<Step, () => string> = {
  loader: m['app.instances.create.step.loader'],
  version: m['app.instances.create.step.version'],
  details: m['app.instances.create.step.details'],
};
