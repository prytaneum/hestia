import type { ReactNode } from 'react';

import { TilePreview, type TileSubject } from '@/components/tile-preview';
import { Button } from '@/components/ui/button';
import { DialogTitle } from '@/components/ui/dialog';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

import type { CreateStep } from '../model/create-form';
import { StepTrail } from './create-steps';
import { SoftwareIcon } from './software-icon';

export function CreateLayout({
  title,
  steps,
  step,
  subject,
  software,
  name,
  submitLabel,
  ready,
  pending,
  children,
  onBack,
  onClose,
  onSubmit,
}: {
  title: string;
  steps: readonly CreateStep[];
  step: CreateStep;
  subject: TileSubject;
  software: string;
  name: ReactNode;
  submitLabel: string;
  ready: boolean;
  pending: boolean;
  children: ReactNode;
  onBack: () => void;
  onClose: () => void;
  onSubmit: () => void;
}) {
  const index = steps.indexOf(step);
  const last = index === steps.length - 1;

  return (
    <form
      className="grid min-h-0 grid-cols-[16rem_minmax(0,1fr)]"
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit();
      }}
    >
      <div className="flex min-h-0 flex-col items-center justify-center gap-4 border-r border-border bg-background px-6 py-8">
        <TilePreview subject={subject}>
          <SoftwareIcon software={software} size="full" className="ring-0" />
        </TilePreview>
        {name}
      </div>

      <div className="flex min-h-0 min-w-0 flex-col">
        <div className="flex h-11 shrink-0 items-center gap-4 border-b border-border pr-12 pl-5">
          <DialogTitle>{title}</DialogTitle>
          <StepTrail steps={steps} index={index} />
        </div>

        <div className="flex min-h-108 flex-1 flex-col gap-6 overflow-y-auto p-5">
          {children}
        </div>

        <div className="flex shrink-0 items-center gap-2 border-t border-border px-5 py-3">
          {index > 0 && (
            <Button
              type="button"
              variant="ghost"
              disabled={pending}
              onClick={onBack}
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
          <Button type="submit" variant="ember" disabled={!ready || pending}>
            {pending && <Spinner data-icon="inline-start" />}
            {last ? submitLabel : m['app.action.next']()}
          </Button>
        </div>
      </div>
    </form>
  );
}
