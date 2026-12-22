import { useState } from 'react';

import type { Server, Software } from '@/api/server';
import { ErrorText } from '@/components/error-text';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { m } from '@/paraglide/messages.js';

import { isBusy } from '../model/status';
import { useLifecycle } from '../queries/lifecycle';
import { useUpdateServer } from '../queries/servers';
import { useSoftwareVersions } from '../queries/software';
import { VersionFields } from './version-fields';

interface ChangeVersionProps {
  server: Server;
  software: Software;
}

export function ChangeVersionDialog({
  open,
  onOpenChange,
  ...props
}: ChangeVersionProps & {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{m['app.servers.change_version.title']()}</DialogTitle>
          <DialogDescription>
            {m['app.servers.change_version.description']()}
          </DialogDescription>
        </DialogHeader>
        <ChangeVersionForm {...props} onDone={() => onOpenChange(false)} />
      </DialogContent>
    </Dialog>
  );
}

function ChangeVersionForm({
  server,
  software,
  onDone,
}: ChangeVersionProps & { onDone: () => void }) {
  const update = useUpdateServer(server);
  const install = useLifecycle('install');
  const [game, setGame] = useState(server.gameVersion);
  const [version, setVersion] = useState(server.softwareVersion);
  const supported = useSoftwareVersions(server.remote, software.id, game);
  const unchanged =
    game === server.gameVersion && version === server.softwareVersion;

  return (
    <form
      className="flex flex-col gap-6"
      onSubmit={(event) => {
        event.preventDefault();
        if (unchanged || update.isPending || !supported.isSuccess) return;
        update.mutate(
          { gameVersion: game, softwareVersion: version ?? undefined },
          {
            onSuccess: () => {
              if (!isBusy(server.status)) install.mutate(server);
              onDone();
            },
          },
        );
      }}
    >
      <VersionFields
        remote={server.remote}
        software={software}
        game={game}
        softwareVersion={version}
        onGame={(next) => {
          update.reset();
          setGame(next);
          setVersion(
            next === server.gameVersion ? server.softwareVersion : null,
          );
        }}
        onSoftwareVersion={(next) => {
          update.reset();
          setVersion(next);
        }}
      />
      <ErrorText error={update.error} />
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="outline" />}>
          {m['app.action.cancel']()}
        </DialogClose>
        <Button
          type="submit"
          disabled={unchanged || update.isPending || !supported.isSuccess}
        >
          {m['app.servers.change_version.submit']()}
        </Button>
      </DialogFooter>
    </form>
  );
}
