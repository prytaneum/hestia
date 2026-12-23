import { useId } from 'react';

import type { Remote } from '@/api/daemon';
import { RadioCard } from '@/components/radio-card';
import {
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { RadioGroup } from '@/components/ui/radio-group';
import { Slider } from '@/components/ui/slider';
import { remoteLabel } from '@/features/daemon';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { isPortValid } from '../model/create-form';
import { MEMORY_MIN_MB, MEMORY_STEP_MB, memoryBytes } from '../model/memory';
import type { CreatePlan } from '../queries/create-plan';
import { useMachineStats } from '../queries/stats';

export function SetupStep({
  plan,
  port,
  portNote,
  onRemote,
  onMemory,
  onPort,
}: {
  plan: CreatePlan;
  port: string;
  portNote?: string;
  onRemote: (remote: string) => void;
  onMemory: (megabytes: number) => void;
  onPort: (port: string) => void;
}) {
  const id = useId();
  const { remote, remotes, memoryMax, memoryCeiling } = plan;
  const invalidPort = !isPortValid(port);

  return (
    <>
      {remotes.length > 1 && (
        <section className="flex shrink-0 flex-col gap-2.5">
          <h3 className="text-xs font-medium">
            {m['app.servers.create.runs_on']()}
          </h3>
          <RadioGroup
            aria-label={m['app.servers.create.runs_on']()}
            value={remote}
            onValueChange={(next) => onRemote(next as string)}
            className="grid-cols-2"
          >
            {remotes.map((entry) => (
              <RemoteCard
                key={entry.name}
                id={`${id}-${entry.name}`}
                remote={entry}
              />
            ))}
          </RadioGroup>
        </section>
      )}
      {plan.missing && (
        <FieldError>
          {m['app.servers.create.software_missing']({
            software: plan.missing,
          })}
        </FieldError>
      )}

      <Field>
        <div className="flex items-baseline justify-between text-xs">
          <span id={`${id}-memory`} className="font-medium">
            {m['app.servers.create.memory']()}
          </span>
          <span className="font-mono tabular-nums">
            {formatBytes(memoryBytes(memoryMax))}
          </span>
        </div>
        <Slider
          aria-labelledby={`${id}-memory`}
          value={[memoryMax]}
          min={MEMORY_MIN_MB}
          max={memoryCeiling}
          step={MEMORY_STEP_MB}
          disabled={memoryCeiling <= MEMORY_MIN_MB}
          onValueChange={(next) =>
            onMemory(Array.isArray(next) ? next[0] : next)
          }
        />
        <FieldDescription>
          {m['app.servers.create.memory_hint']()}
        </FieldDescription>
      </Field>

      {plan.missing === undefined && (
        <Field data-invalid={invalidPort} className="w-1/2">
          <FieldLabel htmlFor={`${id}-port`}>
            {m['app.servers.create.port']()}
          </FieldLabel>
          <Input
            id={`${id}-port`}
            inputMode="numeric"
            className="font-mono"
            placeholder={m['app.servers.create.port_auto']()}
            value={port}
            aria-invalid={invalidPort}
            onChange={(event) => onPort(event.target.value)}
          />
          {portNote && <FieldDescription>{portNote}</FieldDescription>}
          {invalidPort && (
            <FieldError>{m['app.servers.port.invalid']()}</FieldError>
          )}
        </Field>
      )}
    </>
  );
}

function RemoteCard({ id, remote }: { id: string; remote: Remote }) {
  const memory = useMachineStats(remote.name)?.memory;
  return (
    <RadioCard
      id={id}
      value={remote.name}
      title={remoteLabel(remote)}
      description={
        memory &&
        m['app.servers.create.memory_free']({
          size: formatBytes(memory.total - memory.used),
        })
      }
    />
  );
}
