import { useId, useState } from 'react';

import type { Server, ServerRef } from '@/api/server';
import { Stat } from '@/components/detail/stat';
import { ErrorText } from '@/components/error-text';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Label } from '@/components/ui/label';
import { Spinner } from '@/components/ui/spinner';
import { KeyNotice } from '@/features/content';
import { m } from '@/paraglide/messages.js';

import {
  type PackChange,
  type PackChoice,
  packChange,
  packDownload,
} from '../model/pack';
import { isBusy } from '../model/status';
import { useMissingPackKey } from '../queries/content';
import {
  useAddedContent,
  useInstallPack,
  useServerPack,
} from '../queries/pack';
import { useServer } from '../queries/servers';
import { useSoftwareList } from '../queries/software';
import { usePackDialog } from '../store';

const TITLES: Record<PackChange, (pack: { name: string }) => string> = {
  install: m['app.servers.pack.install_title'],
  update: m['app.servers.pack.update_title'],
  reinstall: m['app.servers.pack.reinstall_title'],
};

const SUBMITS: Record<PackChange, () => string> = {
  install: m['app.servers.pack.install'],
  update: m['app.servers.pack.update'],
  reinstall: m['app.servers.pack.reinstall'],
};

export function PackDialog() {
  const { target, pack } = usePackDialog();
  return target && pack && <PackReview target={target} pack={pack} />;
}

function PackReview({ target, pack }: { target: ServerRef; pack: PackChoice }) {
  const { isOpen, close } = usePackDialog();
  const server = useServer(target).data;

  if (!server) return null;

  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && close()}>
      <DialogContent className="sm:max-w-lg">
        <PackForm server={server} pack={pack} onDone={close} />
      </DialogContent>
    </Dialog>
  );
}

function PackForm({
  server,
  pack,
  onDone,
}: {
  server: Server;
  pack: PackChoice;
  onDone: () => void;
}) {
  const id = useId();
  const install = useInstallPack(server);
  const installed = useServerPack(server).data;
  const change = packChange(installed, pack);
  const added = useAddedContent(server);
  const missingKey = useMissingPackKey(server.remote, pack);
  const [clean, setClean] = useState(true);
  const [backup, setBackup] = useState(true);
  const removable = change === 'install' ? added.length : 0;
  const software = useSoftwareList(server.remote).data ?? [];
  const nameOf = (wanted: string) =>
    software.find((entry) => entry.id === wanted)?.name ?? wanted;
  const busy = isBusy(server.status);

  return (
    <form
      className="flex flex-col gap-6"
      onSubmit={(event) => {
        event.preventDefault();
        install.mutate(
          { pack, clean: clean && removable > 0, backup },
          { onSuccess: onDone },
        );
      }}
    >
      <DialogHeader>
        <DialogTitle>{TITLES[change]({ name: pack.name })}</DialogTitle>
        <DialogDescription>
          {change === 'install'
            ? m['app.servers.pack.install_description']()
            : m['app.servers.pack.update_description']()}
        </DialogDescription>
      </DialogHeader>
      <div className="divide-y divide-border border border-border px-3 py-1">
        <Stat
          label={m['app.servers.create.modpack']()}
          value={
            <Change
              from={change === 'install' ? undefined : installed?.version}
              to={pack.version}
            />
          }
        />
        {pack.software && (
          <Stat
            label={m['app.servers.overview.software']()}
            value={
              <Change
                from={
                  pack.software === server.software
                    ? undefined
                    : [nameOf(server.software), server.softwareVersion]
                        .filter(Boolean)
                        .join(' ')
                }
                to={nameOf(pack.software)}
              />
            }
          />
        )}
        {pack.gameVersion && (
          <Stat
            label={m['app.servers.overview.version']()}
            value={<Change from={server.gameVersion} to={pack.gameVersion} />}
          />
        )}
        {change !== 'reinstall' && (
          <Stat
            label={m['app.servers.pack.download']()}
            value={packDownload(pack)}
          />
        )}
      </div>
      <div className="flex flex-col gap-3">
        {removable > 0 && (
          <Label htmlFor={`${id}-clean`} className="font-normal">
            <Checkbox
              id={`${id}-clean`}
              checked={clean}
              disabled={install.isPending}
              onCheckedChange={(next) => setClean(next === true)}
            />
            {added.every(({ folder }) => folder.kind === 'plugin')
              ? m['app.servers.pack.clean_plugins']({ count: removable })
              : m['app.servers.pack.clean_mods']({ count: removable })}
          </Label>
        )}
        <Label htmlFor={`${id}-backup`} className="font-normal">
          <Checkbox
            id={`${id}-backup`}
            checked={backup}
            disabled={install.isPending}
            onCheckedChange={(next) => setBackup(next === true)}
          />
          {m['app.servers.change_software.backup']()}
        </Label>
      </div>
      {missingKey && (
        <KeyNotice catalog={server.remote} provider={missingKey} />
      )}
      <ErrorText error={install.error} />
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="outline" />}>
          {install.isPending
            ? m['app.action.close']()
            : m['app.action.cancel']()}
        </DialogClose>
        <Button
          type="submit"
          disabled={busy || install.isPending || missingKey !== undefined}
        >
          {install.isPending && <Spinner data-icon="inline-start" />}
          {install.isPending && backup
            ? m['app.servers.backups.running']()
            : SUBMITS[change]()}
        </Button>
      </DialogFooter>
    </form>
  );
}

function Change({ from, to }: { from: string | undefined; to: string }) {
  if (!from || from === to) return to;
  return (
    <>
      <span className="text-muted-foreground">{from} → </span>
      {to}
    </>
  );
}
