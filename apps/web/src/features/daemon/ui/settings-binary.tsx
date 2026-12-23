import { useState } from 'react';

import type { DaemonBinary, LocalDaemonStatus } from '@/api/daemon';
import { dialogApi } from '@/api/native/dialog';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { ErrorText } from '@/components/error-text';
import { SettingItem } from '@/components/setting-item';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import { binaryOrigin, needsRestart, runningExecutable } from '../model/binary';
import { useSetDaemonBinary } from '../queries/binary';
import { useRestartDaemon } from '../queries/status';

export function BinaryItem({
  status,
  binary,
}: {
  status: LocalDaemonStatus;
  binary: DaemonBinary | null;
}) {
  const setBinary = useSetDaemonBinary();
  const [restarting, setRestarting] = useState(false);
  const running = runningExecutable(status);
  const outdated = Boolean(running) && needsRestart(status, binary);

  const change = (path: string | null) =>
    setBinary.mutate(path, {
      onSuccess: (next) => setRestarting(needsRestart(status, next)),
    });

  const pick = async () => {
    const path = await dialogApi.pickFile(
      m['app.daemon.binary.picker_title'](),
      [],
    );
    if (path) change(path);
  };

  return (
    <>
      <SettingItem
        label={m['app.daemon.binary.label']()}
        description={
          binary ? (
            <>
              <span className="font-mono break-all">{binary.path}</span>
              {` · ${binaryOrigin(binary)}`}
            </>
          ) : (
            m['app.daemon.binary.none']()
          )
        }
      >
        {binary?.custom && (
          <Button
            variant="ghost"
            size="sm"
            disabled={setBinary.isPending}
            onClick={() => change(null)}
          >
            {m['app.daemon.binary.reset']()}
          </Button>
        )}
        <Button
          variant="outline"
          size="sm"
          disabled={setBinary.isPending}
          onClick={pick}
        >
          {m['app.daemon.binary.change']()}
        </Button>
      </SettingItem>
      {outdated && (
        <SettingItem
          label={m['app.daemon.binary.outdated']()}
          description={<span className="font-mono break-all">{running}</span>}
        >
          <Button size="sm" onClick={() => setRestarting(true)}>
            {m['app.daemon.restart.submit']()}
          </Button>
        </SettingItem>
      )}
      <ErrorText error={setBinary.error} />
      <RestartDialog open={restarting} onOpenChange={setRestarting} />
    </>
  );
}

function RestartDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const restart = useRestartDaemon();

  return (
    <ConfirmDialog
      open={open}
      onOpenChange={(next) => {
        onOpenChange(next);
        if (!next) restart.reset();
      }}
      title={m['app.daemon.restart.title']()}
      description={m['app.daemon.restart.description']()}
      confirmLabel={m['app.daemon.restart.submit']()}
      cancelLabel={m['app.daemon.restart.later']()}
      destructive={false}
      pending={restart.isPending}
      error={restart.error}
      onConfirm={() =>
        restart.mutate(undefined, { onSuccess: () => onOpenChange(false) })
      }
    />
  );
}
