import { Radio } from '@base-ui/react/radio';
import { CheckIcon, ListPlusIcon, PlayIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { useState } from 'react';

import type { Remote } from '@/api/daemon';
import type { Instance } from '@/api/instance';
import type { Server } from '@/api/server';
import { EmptyState } from '@/components/empty-state';
import { ErrorText } from '@/components/error-text';
import { rowState } from '@/components/list/row-state';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { RadioGroup } from '@/components/ui/radio-group';
import { useRemote } from '@/features/daemon';
import {
  InstanceIcon,
  isBusy as isPlaying,
  useInstanceStatuses,
  useInstances,
  useLaunchInstance,
  useLoaderName,
  useQuickPlaySupport,
  useRecentPlays,
} from '@/features/instances';
import { useSaveServer, useServers } from '@/features/multiplayer';
import { formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { sameAddress, serverAddress } from '../model/address';
import { useServer } from '../queries/servers';
import { usePlayDialog } from '../store';

export function PlayDialog() {
  const { isOpen, target, close } = usePlayDialog();
  const remote = useRemote(target?.remote ?? '');

  return (
    <Dialog open={isOpen} onOpenChange={(next) => !next && close()}>
      <DialogContent className="sm:max-w-md">
        {target && remote && (
          <PlayForm target={target} remote={remote} onDone={close} />
        )}
      </DialogContent>
    </Dialog>
  );
}

function PlayForm({
  target,
  remote,
  onDone,
}: {
  target: Server;
  remote: Remote;
  onDone: () => void;
}) {
  const server = useServer(target).data ?? target;
  const address = serverAddress(server, remote);
  const instances = useInstances().data ?? [];
  const joined = new Map(
    (useRecentPlays().data ?? []).flatMap(
      ({ instanceId, target: played, lastPlayed }) =>
        played.kind === 'server' && sameAddress(played.address, address)
          ? [[instanceId, lastPlayed] as const]
          : [],
    ),
  );
  const [all, setAll] = useState(false);
  const [picked, setPicked] = useState<string | null>(null);

  const recency = ({ id }: Instance) => joined.get(id) ?? '';
  const fits = ({ gameVersion }: Instance) =>
    gameVersion === server.gameVersion;
  const ordered = [...instances].sort(
    (a, b) =>
      Number(fits(b)) - Number(fits(a)) ||
      recency(b).localeCompare(recency(a)) ||
      a.name.localeCompare(b.name),
  );
  const matching = ordered.filter(fits);
  const shown = all ? ordered : matching;
  const chosen = shown.find(({ id }) => id === picked) ?? shown.at(0);
  const running = server.status.state === 'running';

  return (
    <>
      <DialogHeader>
        <DialogTitle>
          {m['app.servers.play.title']({ name: server.name })}
        </DialogTitle>
        <DialogDescription>
          {running
            ? m['app.servers.play.description']()
            : m['app.servers.play.stopped']({ name: server.name })}
        </DialogDescription>
      </DialogHeader>
      {shown.length > 0 ? (
        <RadioGroup
          aria-label={m['app.servers.play.instance']()}
          className="flex max-h-72 flex-col gap-0 overflow-y-auto border border-border"
          value={chosen?.id}
          onValueChange={(next) => setPicked(next as string)}
        >
          {shown.map((instance) => (
            <InstanceOption
              key={instance.id}
              instance={instance}
              selected={instance.id === chosen?.id}
              note={
                fits(instance)
                  ? joined.has(instance.id)
                    ? m['app.servers.play.joined']({
                        time: formatRelative(recency(instance)),
                      })
                    : undefined
                  : m['app.servers.play.other_version']()
              }
            />
          ))}
        </RadioGroup>
      ) : (
        <EmptyState
          className="border border-border py-6"
          icon={<PlayIcon />}
          description={m['app.servers.play.no_instance']({
            version: server.gameVersion,
          })}
        />
      )}
      {instances.length > matching.length && (
        <Button
          variant="link"
          size="xs"
          className="h-auto justify-self-start p-0 text-muted-foreground hover:text-foreground"
          onClick={() => setAll(!all)}
        >
          {all
            ? m['app.servers.play.only_matching']({
                version: server.gameVersion,
              })
            : m['app.servers.play.show_others']()}
        </Button>
      )}
      {chosen && (
        <PlayActions
          key={chosen.id}
          instance={chosen}
          name={server.name}
          address={address}
          running={running}
          onDone={onDone}
        />
      )}
    </>
  );
}

function InstanceOption({
  instance,
  selected,
  note,
}: {
  instance: Instance;
  selected: boolean;
  note: string | undefined;
}) {
  const loader = useLoaderName(instance.loader);
  return (
    <Radio.Root
      value={instance.id}
      className={cn(
        'flex cursor-pointer items-center gap-3 border-b border-border px-3 py-2.5 text-left outline-none last:border-b-0 focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-inset',
        rowState(selected),
      )}
    >
      <InstanceIcon instance={instance} />
      <span className="min-w-0 flex-1">
        <span className="block truncate text-sm font-semibold">
          {instance.name}
        </span>
        <span className="mt-0.5 block truncate font-mono text-[11px] text-muted-foreground">
          {`${loader} · ${instance.gameVersion}`}
        </span>
      </span>
      {note && (
        <span className="shrink-0 text-xs text-muted-foreground">{note}</span>
      )}
    </Radio.Root>
  );
}

function PlayActions({
  instance,
  name,
  address,
  running,
  onDone,
}: {
  instance: Instance;
  name: string;
  address: string;
  running: boolean;
  onDone: () => void;
}) {
  const saved = useServers(instance.id).data;
  const save = useSaveServer(instance.id, null);
  const launch = useLaunchInstance();
  const support = useQuickPlaySupport(instance);
  const status = useInstanceStatuses()[instance.id];
  const listed =
    saved?.some((server) => sameAddress(server.address, address)) ?? false;

  return (
    <>
      <ErrorText error={save.error} />
      <DialogFooter>
        <Button
          variant="outline"
          disabled={!saved || listed || save.isPending}
          onClick={() =>
            save.mutate({ name, address, resourcePacks: 'prompt' })
          }
        >
          {listed ? (
            <CheckIcon data-icon="inline-start" />
          ) : (
            <ListPlusIcon data-icon="inline-start" />
          )}
          {listed
            ? m['app.servers.play.listed']()
            : m['app.servers.play.add']()}
        </Button>
        <Button
          variant="ember"
          disabled={
            !running ||
            support?.server === false ||
            (status !== undefined && isPlaying(status))
          }
          onClick={() => {
            launch.mutate({
              id: instance.id,
              quickPlay: { kind: 'server', address },
            });
            onDone();
          }}
        >
          <PlayIcon weight="fill" data-icon="inline-start" />
          {m['app.servers.play.play']()}
        </Button>
      </DialogFooter>
    </>
  );
}
