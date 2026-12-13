import {
  ArrowClockwiseIcon,
  ArrowCounterClockwiseIcon,
  FolderOpenIcon,
  FolderSimpleIcon,
} from '@phosphor-icons/react';
import { open } from '@tauri-apps/plugin-dialog';
import { useState } from 'react';

import type { RelocateMode, StorageSource } from '@/api/storage';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import {
  type RelocateTarget,
  useOpenHome,
  useRestart,
  useStorageInfo,
} from './queries';
import { RelocateDialog } from './relocate-dialog';

const sourceLabel: Record<StorageSource, () => string> = {
  default: m['app.storage.source.default'],
  pointer: m['app.storage.source.pointer'],
  env: m['app.storage.source.env'],
};

const scheduledLabel: Record<RelocateMode, () => string> = {
  switch: m['app.storage.scheduled.switch'],
  move: m['app.storage.scheduled.move'],
};

export function StorageSection() {
  const info = useStorageInfo().data;
  const openHome = useOpenHome();
  const restart = useRestart();
  const [target, setTarget] = useState<RelocateTarget | null>(null);

  if (!info) return null;
  const locked = info.source === 'env';

  const pickFolder = async () => {
    const path = await open({
      directory: true,
      title: m['app.storage.picker_title'](),
      defaultPath: info.home,
    });
    if (typeof path === 'string') setTarget({ kind: 'change', path });
  };

  return (
    <section className="flex flex-col gap-4 border border-border p-4">
      <header className="flex flex-col gap-1">
        <h2 className="text-sm font-medium">{m['app.storage.title']()}</h2>
        <p className="text-xs text-muted-foreground">
          {m['app.storage.description']()}
        </p>
      </header>

      <div className="flex flex-col gap-1.5">
        <span className="text-xs text-muted-foreground">
          {sourceLabel[info.source]()}
        </span>
        <code
          className="truncate bg-muted px-2 py-1.5 font-mono text-xs"
          title={info.home}
        >
          {info.home}
        </code>
        {locked && (
          <p className="text-xs text-muted-foreground">
            {m['app.storage.env_locked']()}
          </p>
        )}
      </div>

      {info.scheduled && (
        <div className="flex flex-col gap-2 border border-border p-3">
          <p className="text-xs">{scheduledLabel[info.scheduled.mode]()}</p>
          <code
            className="truncate bg-muted px-2 py-1.5 font-mono text-xs"
            title={info.scheduled.to}
          >
            {info.scheduled.to}
          </code>
          <Button
            size="sm"
            className="self-start"
            disabled={restart.isPending}
            onClick={() => restart.mutate()}
          >
            <ArrowClockwiseIcon />
            {m['app.storage.scheduled.restart']()}
          </Button>
        </div>
      )}

      <div className="flex flex-wrap gap-2">
        <Button variant="outline" disabled={locked} onClick={pickFolder}>
          <FolderSimpleIcon />
          {m['app.storage.change']()}
        </Button>
        {info.source === 'pointer' && (
          <Button
            variant="ghost"
            onClick={() => setTarget({ kind: 'reset', path: info.defaultHome })}
          >
            <ArrowCounterClockwiseIcon />
            {m['app.storage.reset']()}
          </Button>
        )}
        <Button variant="ghost" onClick={() => openHome.mutate()}>
          <FolderOpenIcon />
          {m['app.storage.open']()}
        </Button>
      </div>

      <RelocateDialog target={target} onClose={() => setTarget(null)} />
    </section>
  );
}
