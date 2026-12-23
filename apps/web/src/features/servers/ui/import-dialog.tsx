import { useSelector } from '@tanstack/react-form';
import { useEffect, useState } from 'react';

import { ErrorText } from '@/components/error-text';
import { useAppForm } from '@/components/form/use-app-form';
import { Dialog, DialogContent } from '@/components/ui/dialog';
import { nameKey } from '@/lib/names';
import { m } from '@/paraglide/messages.js';

import {
  type CreateStep,
  isNameValid,
  isPortValid,
} from '../model/create-form';
import {
  importFormDefaults,
  importRequest,
  importSteps,
  portNote,
  softwareNote,
} from '../model/import-form';
import { useImportPlan } from '../queries/import-plan';
import { useImportServer } from '../queries/servers';
import { CreateLayout } from './create-layout';
import { ReviewStep } from './create-review';
import { SetupStep } from './create-setup';
import { SoftwareStep } from './create-software';
import { FilesStep } from './import-files';

export function ImportDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="overflow-hidden p-0 sm:max-w-3xl">
        <ImportForm onClose={() => onOpenChange(false)} />
      </DialogContent>
    </Dialog>
  );
}

function ImportForm({ onClose }: { onClose: () => void }) {
  const importServer = useImportServer();
  const [path, setPath] = useState<string | null>(null);
  const [step, setStep] = useState<CreateStep>('files');

  const form = useAppForm({
    defaultValues: importFormDefaults,
    onSubmit: ({ value }) => {
      if (!ready || importServer.isPending || !files) return;
      if (!last) {
        setStep(steps[index + 1]);
        return;
      }
      importServer.mutate(
        {
          remote: plan.remote,
          path: files.path,
          server: importRequest(files, {
            ...plan,
            software: software?.id ?? '',
            eula: value.eula,
          }),
        },
        { onSuccess: onClose },
      );
    },
  });
  const values = useSelector(form.store, (state) => state.values);
  const plan = useImportPlan(values, path);
  const { files, software, gameVersion, taken } = plan;
  const steps = importSteps(plan.recognised);
  const index = steps.indexOf(step);
  const last = index === steps.length - 1;

  const problemWith = (name: string) => {
    if (!isNameValid(name)) return m['errors.server.invalid_name']();
    if (taken.has(nameKey(name))) return m['app.name.taken']({ name });
  };
  const ready =
    plan.settled &&
    !problemWith(plan.name) &&
    (step === 'files' ||
      (plan.available && (step === 'software' || isPortValid(plan.port)))) &&
    (!last || values.eula);

  const listed =
    importServer.isPending &&
    taken.has(nameKey(importServer.variables.server.name));
  useEffect(() => {
    if (listed) onClose();
  }, [listed, onClose]);

  const choose = (next: string | null) => {
    setPath(next);
    form.reset({
      ...importFormDefaults,
      name: values.name,
      remote: values.remote,
    });
  };

  return (
    <CreateLayout
      title={m['app.servers.import.title']()}
      steps={steps}
      step={step}
      subject={{
        name: plan.name || m['app.servers.import.title'](),
        meta: files
          ? [software?.name ?? files.found.replaces, gameVersion]
              .filter(Boolean)
              .join(' · ')
          : m['app.servers.import.no_files'](),
      }}
      software={software?.id ?? ''}
      name={
        <form.AppField
          name="name"
          validators={{
            onChange: ({ value }) => {
              const problem = problemWith(value.trim() || plan.name);
              return problem ? { message: problem } : undefined;
            },
          }}
        >
          {(field) => (
            <field.TextField
              id="server-import-name"
              label={m['app.servers.create.name_label']()}
              placeholder={plan.name}
            />
          )}
        </form.AppField>
      }
      submitLabel={m['app.servers.import.title']()}
      ready={ready}
      pending={importServer.isPending}
      onBack={() => {
        importServer.reset();
        setStep(steps[index - 1]);
      }}
      onClose={onClose}
      onSubmit={() => void form.handleSubmit()}
    >
      {step === 'files' && <FilesStep plan={plan} onChoose={choose} />}
      {step === 'software' && files && (
        <SoftwareStep
          plan={plan}
          note={softwareNote(files.found, plan.foundSoftware)}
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
          port={plan.port}
          portNote={portNote(files?.found)}
          onRemote={(next) => form.setFieldValue('remote', next)}
          onMemory={(next) => form.setFieldValue('memoryMax', next)}
          onPort={(next) => form.setFieldValue('port', next)}
        />
      )}
      {step === 'import' && (
        <ReviewStep
          plan={plan}
          files={files}
          port={plan.port}
          eula={values.eula}
          onEula={(next) => form.setFieldValue('eula', next)}
        />
      )}
      <ErrorText
        error={importServer.error ?? (step === 'files' ? null : plan.problem)}
      />
    </CreateLayout>
  );
}
