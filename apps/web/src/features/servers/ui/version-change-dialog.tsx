import { useId, useState } from 'react';

import type { CheckedContent, Server, Software } from '@/api/server';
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
import { m } from '@/paraglide/messages.js';

import { contentIssues } from '../model/compatibility';
import { useContentCheck } from '../queries/content';
import { useChangeVersion } from '../queries/servers';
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
  const id = useId();
  const change = useChangeVersion(server);
  const [game, setGame] = useState(server.gameVersion);
  const [version, setVersion] = useState(server.softwareVersion);
  const [backup, setBackup] = useState(true);
  const supported = useSoftwareVersions(server.remote, software.id, game);
  const check = useContentCheck(server, game);
  const unchanged =
    game === server.gameVersion && version === server.softwareVersion;
  const ready =
    !unchanged && !change.isPending && !check.isLoading && supported.isSuccess;

  return (
    <form
      className="flex flex-col gap-6"
      onSubmit={(event) => {
        event.preventDefault();
        if (!ready) return;
        change.mutate(
          { gameVersion: game, softwareVersion: version ?? undefined, backup },
          { onSuccess: onDone },
        );
      }}
    >
      <VersionFields
        remote={server.remote}
        software={software}
        game={game}
        softwareVersion={version}
        onGame={(next) => {
          setGame(next);
          setVersion(
            next === server.gameVersion ? server.softwareVersion : null,
          );
        }}
        onSoftwareVersion={setVersion}
      />
      {game !== server.gameVersion && (
        <ContentCheck
          version={game}
          content={check.data}
          failed={check.isError}
        />
      )}
      <Label htmlFor={id} className="font-normal">
        <Checkbox
          id={id}
          checked={backup}
          disabled={change.isPending}
          onCheckedChange={(next) => setBackup(next === true)}
        />
        {m['app.servers.change_version.backup']()}
      </Label>
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="outline" />}>
          {change.isPending
            ? m['app.action.close']()
            : m['app.action.cancel']()}
        </DialogClose>
        <Button type="submit" disabled={!ready}>
          {change.isPending && <Spinner data-icon="inline-start" />}
          {change.isPending && backup
            ? m['app.servers.backups.running']()
            : m['app.servers.change_version.submit']()}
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
          m['app.servers.change_version.check_failed']({ version })
        ) : (
          <>
            <Spinner />
            {m['app.servers.change_version.checking']()}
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
        {m['app.servers.change_version.supported']({ version })}
      </p>
    );
  }

  return (
    <div className="flex flex-col gap-2 text-xs">
      <p className="font-medium">
        {m['app.servers.change_version.issues']({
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
            <IssueLabel content={item} game={version} />
          </li>
        ))}
      </ul>
      {issues.some(({ state }) => state === 'outdated') && (
        <p className="text-muted-foreground">
          {m['app.servers.change_version.update_hint']()}
        </p>
      )}
    </div>
  );
}

function IssueLabel({
  content,
  game,
}: {
  content: CheckedContent;
  game: string;
}) {
  if (content.state === 'unsupported') {
    return (
      <span className="shrink-0 text-warning">
        {m['app.servers.change_version.unsupported']({ version: game })}
      </span>
    );
  }
  return (
    <span className="shrink-0 text-muted-foreground">
      {content.state === 'outdated'
        ? m['app.servers.change_version.outdated']({ version: content.version })
        : m['app.servers.change_version.unknown']()}
    </span>
  );
}
