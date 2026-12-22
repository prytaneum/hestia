import { PlayIcon, PowerIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { useState } from 'react';

import type { Instance, InstanceStatus } from '@/api/instance';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { StageProgress } from '@/components/stage/stage-progress';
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

function LaunchProgress({
  status,
  size,
}: {
  status: PreparingStatus;
  size: 'sm' | 'md';
}) {
  const fill = stageFill(status);
  const detail =
    fill !== null && (status.state === 'java' || status.state === 'downloading')
      ? formatProgress(status.done, status.total)
      : undefined;

  return (
    <StageProgress
      label={stageLabel(status)}
      fill={fill}
      detail={detail}
      size={size}
    />
  );
}
