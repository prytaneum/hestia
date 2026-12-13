import { WarningCircleIcon } from '@phosphor-icons/react';

import type { MoveStatus, Relocation } from '@/api/storage';
import { WindowControls } from '@/components/app-shell/window-controls';
import { Button } from '@/components/ui/button';
import { errorMessage } from '@/lib/errors';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { useMoveStatus, useRestart } from './queries';

export function MoveScreen({ relocation }: { relocation: Relocation }) {
  const status = useMoveStatus().data;

  return (
    <div className="flex h-svh flex-col">
      <header
        data-tauri-drag-region
        className="flex h-14 shrink-0 justify-end border-b border-border select-none"
      >
        <WindowControls />
      </header>
      <main className="grid flex-1 place-items-center p-6">
        <div className="flex w-full max-w-md flex-col gap-6 text-xs">
          {status?.state === 'failed' ? (
            <Failed status={status} />
          ) : (
            <Running status={status ?? null} />
          )}
          <dl className="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1.5">
            <dt className="text-muted-foreground">
              {m['app.storage.move.from']()}
            </dt>
            <dd className="truncate font-mono" title={relocation.from}>
              {relocation.from}
            </dd>
            <dt className="text-muted-foreground">
              {m['app.storage.move.to']()}
            </dt>
            <dd className="truncate font-mono" title={relocation.to}>
              {relocation.to}
            </dd>
          </dl>
        </div>
      </main>
    </div>
  );
}

function Running({ status }: { status: MoveStatus | null }) {
  const { done, total } =
    status?.state === 'running' ? status : { done: 0, total: 0 };
  const percent = total > 0 ? Math.round((done / total) * 100) : 0;

  return (
    <div className="flex flex-col gap-3">
      <h1 className="text-sm font-medium">{m['app.storage.move.title']()}</h1>
      <div className="h-1 bg-muted">
        <div
          className="h-full bg-primary transition-[width] duration-200"
          style={{ width: `${percent}%` }}
        />
      </div>
      <div className="flex justify-between text-muted-foreground">
        <span>
          {m['app.storage.move.progress']({
            done: formatBytes(done),
            total: formatBytes(total),
          })}
        </span>
        <span>{percent}%</span>
      </div>
      <p className="text-muted-foreground">
        {m['app.storage.move.keep_open']()}
      </p>
    </div>
  );
}

function Failed({
  status,
}: {
  status: Extract<MoveStatus, { state: 'failed' }>;
}) {
  const restart = useRestart();

  return (
    <div className="flex flex-col gap-3">
      <h1 className="flex items-center gap-2 text-sm font-medium text-destructive">
        <WarningCircleIcon className="size-4" />
        {m['app.storage.move.failed']()}
      </h1>
      <p>{errorMessage(status.error)}</p>
      <p className="text-muted-foreground">
        {m['app.storage.move.failed_hint']()}
      </p>
      <Button
        className="self-start"
        disabled={restart.isPending}
        onClick={() => restart.mutate()}
      >
        {m['app.storage.move.restart']()}
      </Button>
    </div>
  );
}
