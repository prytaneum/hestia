import {
  ArrowsClockwiseIcon,
  CaretDownIcon,
  PlayIcon,
  PowerIcon,
  SkullIcon,
  XIcon,
} from '@phosphor-icons/react';
import { type MouseEvent, useState } from 'react';

import type { Server } from '@/api/server';
import { type Action, ActionItems } from '@/components/action-items';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { StageProgress } from '@/components/stage/stage-progress';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Spinner } from '@/components/ui/spinner';
import { formatProgress } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import {
  isAlive,
  isBusy,
  isPreparing,
  stageFill,
  stageLabel,
} from '../model/status';
import { useLifecycle } from '../queries/lifecycle';

const SIZE = { sm: 'sm', md: 'default', square: 'icon-lg' } as const;

export function LaunchControl({
  server,
  size = 'md',
  disabled,
}: {
  server: Server;
  size?: keyof typeof SIZE;
  disabled?: boolean;
}) {
  const start = useLifecycle('start');
  const stop = useLifecycle('stop');
  const { status } = server;
  const square = size === 'square';

  const act = (action: typeof start) => (event: MouseEvent) => {
    event.preventDefault();
    event.stopPropagation();
    action.mutate(server);
  };

  if (status.state === 'running' || status.state === 'stopping') {
    const stopping = status.state === 'stopping' || stop.isPending;
    const label = stopping
      ? m['app.servers.status.stopping']()
      : m['app.servers.action.stop']();
    return (
      <Button
        variant="outline"
        size={SIZE[size]}
        aria-label={label}
        title={label}
        disabled={disabled || stopping}
        onClick={act(stop)}
      >
        {stopping ? <Spinner /> : <PowerIcon weight="bold" />}
        {!square && label}
      </Button>
    );
  }

  if (isPreparing(status) && !square) {
    const fill = stageFill(status);
    return (
      <StageProgress
        label={stageLabel(status)}
        fill={fill}
        detail={
          fill !== null && 'done' in status
            ? formatProgress(status.done, status.total)
            : undefined
        }
        size={size}
      />
    );
  }

  const label = m['app.servers.action.start']();
  const pending = isPreparing(status) || start.isPending;
  return (
    <Button
      variant="ember"
      size={SIZE[size]}
      aria-label={label}
      title={label}
      disabled={disabled || pending}
      onClick={act(start)}
    >
      {pending ? <Spinner /> : <PlayIcon weight="fill" />}
      {!square && label}
    </Button>
  );
}

export function PowerMenu({
  server,
  disabled,
}: {
  server: Server;
  disabled?: boolean;
}) {
  const stop = useLifecycle('stop');
  const restart = useLifecycle('restart');
  const kill = useLifecycle('kill');
  const [killing, setKilling] = useState(false);
  const { name, status } = server;
  if (!isBusy(status)) return null;

  const label = m['app.servers.action.power']();
  const killLabel = m['app.servers.action.kill']();
  const alive = isAlive(status);
  const actions: Action[] = alive
    ? [
        {
          id: 'restart',
          label: m['app.servers.action.restart'](),
          icon: ArrowsClockwiseIcon,
          onSelect: () => restart.mutate(server),
          disabled: status.state !== 'running',
        },
        {
          id: 'kill',
          label: killLabel,
          icon: SkullIcon,
          onSelect: () => setKilling(true),
          destructive: true,
        },
      ]
    : [
        {
          id: 'cancel',
          label:
            status.state === 'copying'
              ? m['app.action.cancel']()
              : m['app.servers.action.cancel'](),
          icon: XIcon,
          onSelect: () => stop.mutate(server),
        },
      ];

  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger
          render={
            <Button
              variant="outline"
              size="icon"
              aria-label={label}
              title={label}
              disabled={disabled}
            />
          }
        >
          <CaretDownIcon />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-44">
          <ActionItems
            actions={actions}
            item={DropdownMenuItem}
            separator={DropdownMenuSeparator}
          />
        </DropdownMenuContent>
      </DropdownMenu>
      <ConfirmDialog
        open={killing}
        onOpenChange={setKilling}
        title={m['app.servers.kill.title']({ name })}
        description={m['app.servers.kill.description']()}
        confirmLabel={killLabel}
        onConfirm={() => {
          kill.mutate(server);
          setKilling(false);
        }}
      />
    </>
  );
}
