import { useId, useState } from 'react';

import type { CheckedContent, Server, ServerRef } from '@/api/server';
import { OptionSelect } from '@/components/option-select';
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
import { Field, FieldLabel } from '@/components/ui/field';
import { Label } from '@/components/ui/label';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

import { contentIssues, losesModdedBlocks } from '../model/compatibility';
import { isBusy } from '../model/status';
import { useContentCheck } from '../queries/content';
import { useChangeSoftware, useServer } from '../queries/servers';
import { useSoftwareList, useSoftwareVersions } from '../queries/software';
import { useChangeDialog } from '../store';
import { VersionFields } from './version-fields';

export function ChangeSoftwareDialog() {
  const { target } = useChangeDialog();
  return target && <ChangeSoftware target={target} />;
}

function ChangeSoftware({ target }: { target: ServerRef }) {
  const { isOpen, softwareVersion, close } = useChangeDialog();
  const server = useServer(target).data;

  if (!server) return null;

  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && close()}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{m['app.servers.change_software.title']()}</DialogTitle>
          <DialogDescription>
            {m['app.servers.change_software.description']()}
          </DialogDescription>
        </DialogHeader>
        <ChangeSoftwareForm
          server={server}
          suggested={softwareVersion}
          onDone={close}
        />
      </DialogContent>
    </Dialog>
  );
}

function ChangeSoftwareForm({
  server,
  suggested,
  onDone,
}: {
  server: Server;
  suggested: string | null;
  onDone: () => void;
}) {
  const id = useId();
  const change = useChangeSoftware(server);
  const available = useSoftwareList(server.remote).data ?? [];
  const [softwareId, setSoftwareId] = useState(server.software);
  const [game, setGame] = useState(server.gameVersion);
  const [version, setVersion] = useState(suggested ?? server.softwareVersion);
  const [backup, setBackup] = useState(true);
  const software = available.find((entry) => entry.id === softwareId);
  const supported = useSoftwareVersions(server.remote, softwareId, game);
  const check = useContentCheck(server, softwareId, game);
  const switching = softwareId !== server.software;
  const moved = switching || game !== server.gameVersion;
  const mustStop = switching && isBusy(server.status);
  const ready =
    (moved || version !== server.softwareVersion) &&
    !mustStop &&
    !change.isPending &&
    !check.isLoading &&
    supported.isSuccess;

  const retarget = (nextSoftware: string, nextGame: string) => {
    setSoftwareId(nextSoftware);
    setGame(nextGame);
    setVersion(
      nextSoftware === server.software && nextGame === server.gameVersion
        ? server.softwareVersion
        : null,
    );
  };

  return (
    <form
      className="flex flex-col gap-6"
      onSubmit={(event) => {
        event.preventDefault();
        if (!ready) return;
        change.mutate(
          {
            software: softwareId,
            gameVersion: game,
            softwareVersion: version ?? undefined,
            backup,
          },
          { onSuccess: onDone },
        );
      }}
    >
      <div className="flex flex-col gap-3">
        <Field>
          <FieldLabel htmlFor={`${id}-software`}>
            {m['app.servers.create.software']()}
          </FieldLabel>
          <OptionSelect
            id={`${id}-software`}
            className="w-full"
            options={available.map((entry) => ({
              value: entry.id,
              label: entry.name,
            }))}
            value={softwareId}
            onChange={(next) => retarget(next, game)}
          />
        </Field>
        {software && (
          <VersionFields
            remote={server.remote}
            software={software}
            game={game}
            softwareVersion={version}
            onGame={(next) => retarget(softwareId, next)}
            onSoftwareVersion={setVersion}
          />
        )}
      </div>
      {moved && (
        <ContentCheck
          version={switching && software ? `${software.name} ${game}` : game}
          content={check.data}
          failed={check.isError}
        />
      )}
      <Label htmlFor={`${id}-backup`} className="font-normal">
        <Checkbox
          id={`${id}-backup`}
          checked={backup}
          disabled={change.isPending}
          onCheckedChange={(next) => setBackup(next === true)}
        />
        {m['app.servers.change_software.backup']()}
      </Label>
      <DialogFooter>
        {mustStop && (
          <p className="mr-auto self-center text-xs text-muted-foreground">
            {m['app.servers.change_software.stop_first']()}
          </p>
        )}
        <DialogClose render={<Button type="button" variant="outline" />}>
          {change.isPending
            ? m['app.action.close']()
            : m['app.action.cancel']()}
        </DialogClose>
        <Button type="submit" disabled={!ready}>
          {change.isPending && <Spinner data-icon="inline-start" />}
          {change.isPending && backup
            ? m['app.servers.backups.running']()
            : m['app.servers.change_software.submit']()}
        </Button>
      </DialogFooter>
    </form>
  );
}

function ContentCheck({
  version,
  content,
  failed,
}: {
  version: string;
  content: CheckedContent[] | undefined;
  failed: boolean;
}) {
  if (failed || !content) {
    return (
      <p className="flex items-center gap-2 text-xs text-muted-foreground">
        {failed ? (
          m['app.servers.change_software.check_failed']({ version })
        ) : (
          <>
            <Spinner />
            {m['app.servers.change_software.checking']()}
          </>
        )}
      </p>
    );
  }
  if (content.length === 0) return null;

  const issues = contentIssues(content);
  if (issues.length === 0) {
    return (
      <p className="text-xs text-muted-foreground">
        {m['app.servers.change_software.supported']({ version })}
      </p>
    );
  }

  return (
    <div className="flex flex-col gap-2 text-xs">
      <p className="font-medium">
        {m['app.servers.change_software.issues']({
          count: issues.length,
          version,
        })}
      </p>
      <ul className="max-h-48 divide-y divide-border overflow-y-auto border border-border px-3 py-1">
        {issues.map((item) => (
          <li
            key={`${item.kind}/${item.fileName}`}
            className="flex justify-between gap-4 py-1.5"
          >
            <span className="truncate">{item.name}</span>
            <IssueLabel content={item} version={version} />
          </li>
        ))}
      </ul>
      {losesModdedBlocks(issues) && (
        <p className="text-muted-foreground">
          {m['app.servers.change_software.lost_blocks']()}
        </p>
      )}
      {issues.some(({ state }) => state === 'outdated') && (
        <p className="text-muted-foreground">
          {m['app.servers.change_software.update_hint']()}
        </p>
      )}
    </div>
  );
}

function IssueLabel({
  content,
  version,
}: {
  content: CheckedContent;
  version: string;
}) {
  if (content.state === 'unsupported') {
    return (
      <span className="shrink-0 text-warning">
        {m['app.servers.change_software.unsupported']({ version })}
      </span>
    );
  }
  return (
    <span className="shrink-0 text-muted-foreground">
      {content.state === 'outdated'
        ? m['app.servers.change_software.outdated']({
            version: content.version,
          })
        : m['app.servers.change_software.unknown']()}
    </span>
  );
}
