import { PlayIcon, PowerIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { useState } from 'react';

import type { Instance, InstanceStatus } from '@/api/instance';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { formatProgress } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import {
  isPreparing,
  type PreparingStatus,
  stageFill,
  stageLabel,
} from '../model/status';
import { useLaunchInstance, useStopInstance } from '../queries/session';

type Size = 'sm' | 'md' | 'square' | 'hero';

const IDLE_SIZE = {
  sm: 'sm',
  md: 'default',
  square: 'icon-lg',
  hero: 'lg',
} as const;

const HERO =
  "-mt-7 h-15 w-56 gap-2.5 border-0 text-lg font-bold ring-4 ring-card [&_svg:not([class*='size-'])]:size-5";

export function LaunchControl({
  instance,
  status,
  size = 'md',
}: {
  instance: Instance;
  status: InstanceStatus | undefined;
  size?: Size;
}) {
  const launch = useLaunchInstance();
  const stop = useStopInstance();
  const [stopping, setStopping] = useState(false);
  const square = size === 'square';
  const hero = size === 'hero';

  const halt = (event: React.MouseEvent) => {
    event.preventDefault();
    event.stopPropagation();
  };

  if (status?.state === 'running') {
    const label = m['app.instances.action.stop']();
    return (
      <>
        <Button
          variant={hero ? 'secondary' : 'outline'}
          size={IDLE_SIZE[size]}
          className={cn(hero && HERO)}
          aria-label={label}
          title={label}
          disabled={stop.isPending}
          onClick={(event) => {
            halt(event);
            setStopping(true);
          }}
        >
          <PowerIcon weight="bold" />
          {!square && label}
        </Button>
        <ConfirmDialog
          open={stopping}
          onOpenChange={setStopping}
          title={m['app.instances.stop.title']({ name: instance.name })}
          description={m['app.instances.stop.description']()}
          confirmLabel={label}
          onConfirm={() => {
            stop.mutate(instance.id);
            setStopping(false);
          }}
        />
      </>
    );
  }

  if (isPreparing(status) && !square) {
    return hero ? null : <LaunchProgress status={status} size={size} />;
  }

  const label = m['app.instances.action.play']();
  const pending = isPreparing(status) || launch.isPending;
  return (
    <Button
      size={IDLE_SIZE[size]}
      aria-label={label}
      title={label}
      disabled={pending}
      variant="ember"
      className={cn(hero && HERO)}
      onClick={(event) => {
        halt(event);
        launch.mutate({ id: instance.id });
      }}
    >
      {pending ? <Spinner /> : <PlayIcon weight="fill" />}
      {!square && label}
    </Button>
  );
}

const BOX = { sm: 'h-7 w-44', md: 'h-8 w-56' } as const;

function LaunchProgress({
  status,
  size,
}: {
  status: PreparingStatus;
  size: keyof typeof BOX;
}) {
  const stage = stageLabel(status);
  const fill = stageFill(status);
  const percent = fill === null ? null : Math.floor(fill * 100);
  const detail =
    fill !== null && (status.state === 'java' || status.state === 'downloading')
      ? formatProgress(status.done, status.total)
      : undefined;

  const face = (
    <span className="flex min-w-0 items-baseline gap-1 px-2.5">
      <span className="truncate">{stage}</span>
      {percent !== null && (
        <span className="shrink-0 tabular-nums">{percent}%</span>
      )}
    </span>
  );

  return (
    <div
      role="progressbar"
      aria-label={stage}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={percent ?? undefined}
      aria-valuetext={
        percent === null
          ? stage
          : m['app.instances.status.launching']({
              stage,
              percent: String(percent),
            })
      }
      aria-busy={percent === null || undefined}
      title={detail}
      className={cn(
        'relative flex items-center overflow-hidden border border-border bg-muted text-xs font-medium',
        BOX[size],
      )}
    >
      {face}
      {fill !== null ? (
        <div
          aria-hidden
          className="absolute inset-0 flex items-center bg-ember text-ember-foreground transition-[clip-path] duration-300 ease-linear motion-reduce:transition-none"
          style={{ clipPath: `inset(0 ${100 - fill * 100}% 0 0)` }}
        >
          {face}
        </div>
      ) : (
        <div
          aria-hidden
          className="absolute inset-x-0 bottom-0 h-0.5 animate-pulse bg-ember"
        />
      )}
    </div>
  );
}
