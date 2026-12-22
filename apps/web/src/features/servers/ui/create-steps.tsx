import { CheckIcon } from '@phosphor-icons/react';
import { cn } from 'cn';

import { m } from '@/paraglide/messages.js';

import { CREATE_STEPS, type CreateStep } from '../model/create-form';

const stepLabel: Record<CreateStep, () => string> = {
  software: m['app.servers.create.step.software'],
  setup: m['app.servers.create.step.setup'],
  create: m['app.servers.create.step.create'],
};

export function StepTrail({ index }: { index: number }) {
  return (
    <ol className="ml-auto flex items-center gap-4 text-xs text-muted-foreground">
      {CREATE_STEPS.map((step, position) => (
        <li
          key={step}
          aria-current={position === index ? 'step' : undefined}
          className={cn(
            'flex items-center gap-1.5',
            position === index && 'font-semibold text-foreground',
          )}
        >
          <span
            className={cn(
              'grid size-4.5 place-items-center bg-muted text-[10px] tabular-nums',
              position === index && 'bg-ember text-ember-foreground',
            )}
          >
            {position < index ? <CheckIcon weight="bold" /> : position + 1}
          </span>
          {stepLabel[step]()}
        </li>
      ))}
    </ol>
  );
}
