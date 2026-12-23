import { HardDrivesIcon } from '@phosphor-icons/react';

import type { Software } from '@/api/server';
import { PickerTile } from '@/components/picker-tile';
import { QueryState } from '@/components/query-state';
import { RadioGroup } from '@/components/ui/radio-group';
import { Skeleton } from '@/components/ui/skeleton';
import { m } from '@/paraglide/messages.js';

import type { CreatePlan } from '../queries/create-plan';
import { useSoftwareList } from '../queries/software';
import { useSoftwareVisual } from './software-icon';
import { VersionFields } from './version-fields';

export function SoftwareStep({
  plan,
  note,
  onSoftware,
  onGame,
  onSoftwareVersion,
}: {
  plan: CreatePlan;
  note?: string;
  onSoftware: (software: string) => void;
  onGame: (version: string) => void;
  onSoftwareVersion: (version: string) => void;
}) {
  const { remote, software, gameVersion, softwareVersion } = plan;
  const list = useSoftwareList(remote);
  const summary = useSoftwareVisual(software?.id ?? '')?.summary();
  const label = m['app.servers.create.software']();

  return (
    <>
      <section className="flex shrink-0 flex-col gap-2.5">
        <h3 className="text-xs font-medium">{label}</h3>
        {note && <p className="text-xs text-muted-foreground">{note}</p>}
        <QueryState query={list} pending={<Skeleton className="h-58" />}>
          {(entries) => (
            <RadioGroup
              aria-label={label}
              value={software?.id ?? null}
              onValueChange={(next) => onSoftware(next as string)}
              className="grid-cols-4"
            >
              {entries.map((entry) => (
                <SoftwareTile key={entry.id} software={entry} />
              ))}
            </RadioGroup>
          )}
        </QueryState>
        {summary && !note && (
          <p className="text-xs text-muted-foreground">{summary}</p>
        )}
      </section>
      {software && (
        <VersionFields
          remote={remote}
          software={software}
          game={gameVersion}
          softwareVersion={softwareVersion}
          onGame={onGame}
          onSoftwareVersion={onSoftwareVersion}
        />
      )}
    </>
  );
}

function SoftwareTile({ software }: { software: Software }) {
  const visual = useSoftwareVisual(software.id);
  return (
    <PickerTile
      value={software.id}
      label={software.name}
      src={visual?.symbol}
      icon={visual?.icon ?? HardDrivesIcon}
    />
  );
}
