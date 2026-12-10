import { CaretLeftIcon, CaretRightIcon } from '@phosphor-icons/react';

import { StepDots } from '@/components/controls/step-dots';
import { DialogFooter } from '@/components/layout/dialog';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

export function WizardFooter({
  steps,
  step,
  canAdvance,
  selectedCount,
  onCancel,
  onStepChange,
  onInstall,
}: {
  steps: string[];
  step: number;
  canAdvance: boolean;
  selectedCount?: number;
  onCancel: () => void;
  onStepChange: (step: number) => void;
  onInstall: () => void;
}) {
  const stepId = steps[Math.min(step, steps.length - 1)];
  return (
    <DialogFooter className="items-center">
      <div className="mr-auto flex items-center gap-3">
        <StepDots steps={steps} active={Math.min(step, steps.length - 1)} />
        {selectedCount !== undefined && selectedCount > 0 && (
          <span className="text-[11px] text-muted-foreground">
            {m['content.selected_count']({ count: selectedCount })}
          </span>
        )}
      </div>
      {step === 0 ? (
        <Button type="button" variant="outline" onClick={onCancel}>
          {m['app.action.cancel']()}
        </Button>
      ) : (
        <Button
          type="button"
          variant="outline"
          data-icon="inline-start"
          onClick={() => onStepChange(Math.max(0, step - 1))}
        >
          <CaretLeftIcon />
          {m['app.action.back']()}
        </Button>
      )}
      {stepId === 'review' ? (
        <Button
          type="button"
          disabled={!canAdvance}
          variant="ember"
          onClick={onInstall}
        >
          {m['app.action.install']()}
        </Button>
      ) : (
        <Button
          type="button"
          data-icon="inline-end"
          disabled={!canAdvance}
          variant="ember"
          onClick={() => onStepChange(step + 1)}
        >
          {m['app.action.next']()}
          <CaretRightIcon />
        </Button>
      )}
    </DialogFooter>
  );
}
