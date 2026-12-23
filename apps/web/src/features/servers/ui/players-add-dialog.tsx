import { type ReactNode, useId, useState } from 'react';

import type { Player, PlayerChange, Server } from '@/api/server';
import { ErrorText } from '@/components/error-text';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { AccountAvatar } from '@/features/auth';
import { m } from '@/paraglide/messages.js';

import { findPlayer, isPlayerName, presenceLabel } from '../model/players';
import { useChangePlayer, useFindProfile } from '../queries/players';
import { usePlayerDialog } from '../store';
import { ReasonField } from './players-dialogs';

type AddAs = 'allow' | 'op' | 'ban';

const FACE = 28;

const choices: Record<
  AddAs,
  { label: () => string; hint: () => string; submit: () => string }
> = {
  allow: {
    label: m['app.servers.players.new.whitelist'],
    hint: m['app.servers.players.new.allow_hint'],
    submit: m['app.servers.players.action.allow'],
  },
  op: {
    label: m['app.servers.players.operator'],
    hint: m['app.servers.players.new.op_hint'],
    submit: m['app.servers.players.action.op'],
  },
  ban: {
    label: m['app.servers.players.action.ban'],
    hint: m['app.servers.players.new.ban_hint'],
    submit: m['app.servers.players.action.ban'],
  },
};

interface AddProps {
  server: Server;
  players: Player[];
  onAdded: (name: string) => void;
}

export function AddPlayerDialog({ onAdded, ...props }: AddProps) {
  const { dialog, name, close } = usePlayerDialog();

  return (
    <Dialog open={dialog === 'add'} onOpenChange={(next) => !next && close()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{m['app.servers.players.add']()}</DialogTitle>
        </DialogHeader>
        <AddPlayerForm
          {...props}
          initial={name}
          onAdded={(added) => {
            close();
            onAdded(added);
          }}
        />
      </DialogContent>
    </Dialog>
  );
}

function AddPlayerForm({
  server,
  players,
  initial,
  onAdded,
}: AddProps & { initial: string }) {
  const id = useId();
  const [value, setValue] = useState(initial);
  const [as, setAs] = useState<AddAs>('allow');
  const [reason, setReason] = useState('');
  const add = useChangePlayer(server, true);
  const typed = value.trim();
  const valid = isPlayerName(typed);
  const known = findPlayer(players, typed);
  const profile = useFindProfile(valid && !known ? typed : null);
  const name = known?.name ?? profile?.name ?? typed;
  const choice = choices[as];

  const submit = () => {
    if (!valid || add.isPending) return;
    const change: PlayerChange =
      as === 'ban'
        ? { action: as, reason: reason.trim() || null }
        : { action: as };
    add.mutate({ player: name, change }, { onSuccess: () => onAdded(name) });
  };

  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        submit();
      }}
    >
      <Field>
        <FieldLabel htmlFor={id}>
          {m['app.servers.players.new.name']()}
        </FieldLabel>
        <Input
          id={id}
          autoFocus
          autoComplete="off"
          spellCheck={false}
          value={value}
          disabled={add.isPending}
          onChange={(event) => {
            setValue(event.target.value);
            add.reset();
          }}
        />
        {!valid ? (
          <Account>
            {typed === ''
              ? m['app.servers.players.new.empty']()
              : m['app.servers.players.new.invalid']()}
          </Account>
        ) : (
          <Account name={name} uuid={known?.uuid ?? profile?.uuid ?? null}>
            {known
              ? knownLabel(known)
              : profile === undefined
                ? null
                : profile === null
                  ? m['app.servers.players.new.unknown']()
                  : m['app.servers.players.new.fresh']()}
          </Account>
        )}
      </Field>

      <Field>
        <ToggleGroup
          variant="outline"
          size="sm"
          spacing={0}
          className="w-full"
          value={[as]}
          onValueChange={([next]) => {
            if (next) setAs(next as AddAs);
          }}
        >
          {Object.entries(choices).map(([key, { label }]) => (
            <ToggleGroupItem key={key} value={key} className="flex-1">
              {label()}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
        <FieldDescription>{choice.hint()}</FieldDescription>
      </Field>

      {as === 'ban' && <ReasonField value={reason} onChange={setReason} />}
      <ErrorText error={add.error} />
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="outline" />}>
          {m['app.action.cancel']()}
        </DialogClose>
        <Button
          type="submit"
          variant={as === 'ban' ? 'destructive' : 'default'}
          disabled={!valid || add.isPending}
        >
          {add.isPending && <Spinner data-icon="inline-start" />}
          {choice.submit()}
        </Button>
      </DialogFooter>
    </form>
  );
}

function knownLabel(player: Player): string {
  if (player.ban) return presenceLabel.banned();
  return player.onlineSince || player.lastSeen
    ? m['app.servers.players.new.has_played']()
    : m['app.servers.players.never_joined']();
}

function Account({
  name,
  uuid = null,
  children,
}: {
  name?: string;
  uuid?: string | null;
  children: ReactNode;
}) {
  if (!name) {
    return (
      <div className="flex h-11 items-center border border-dashed border-input px-2 text-xs text-muted-foreground">
        {children}
      </div>
    );
  }
  return (
    <div className="flex h-11 items-center gap-2.5 bg-muted px-2 text-xs">
      <AccountAvatar uuid={uuid} name={name} size={FACE} />
      <span className="truncate font-medium">{name}</span>
      <span className="ml-auto shrink-0 text-muted-foreground">{children}</span>
    </div>
  );
}
