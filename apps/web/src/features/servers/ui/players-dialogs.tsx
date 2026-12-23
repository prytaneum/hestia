import { type ReactNode, useId, useState } from 'react';

import type { Player, PlayerChange, Server } from '@/api/server';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { formatList } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { lacksAccess } from '../model/players';
import { useChangePlayer, useSetWhitelist } from '../queries/players';
import { usePlayerDialog } from '../store';

const MAX_REASON_CHARS = 256;

export function KickPlayerDialog({ server }: { server: Server }) {
  const { dialog, player } = usePlayerDialog();
  const name = player?.name ?? '';
  const [reason, setReason] = useState('');

  return (
    <ChangeDialog
      server={server}
      open={dialog === 'kick'}
      title={m['app.servers.players.dialog.kick_title']({ name })}
      description={m['app.servers.players.dialog.kick_description']()}
      confirmLabel={m['app.servers.players.action.kick']()}
      change={{ action: 'kick', reason: reason.trim() || null }}
      onClosed={() => setReason('')}
    >
      <ReasonField value={reason} onChange={setReason} />
    </ChangeDialog>
  );
}

export function BanPlayerDialog({ server }: { server: Server }) {
  const { dialog, player } = usePlayerDialog();
  const name = player?.name ?? '';
  const [reason, setReason] = useState('');

  return (
    <ChangeDialog
      server={server}
      open={dialog === 'ban'}
      title={m['app.servers.players.dialog.ban_title']({ name })}
      description={
        player?.onlineSince
          ? m['app.servers.players.dialog.ban_online']()
          : m['app.servers.players.dialog.ban_offline']()
      }
      confirmLabel={m['app.servers.players.action.ban']()}
      change={{ action: 'ban', reason: reason.trim() || null }}
      onClosed={() => setReason('')}
    >
      <ReasonField value={reason} onChange={setReason} />
    </ChangeDialog>
  );
}

export function OperatorDialog({ server }: { server: Server }) {
  const { dialog, player } = usePlayerDialog();
  const name = player?.name ?? '';

  return (
    <ChangeDialog
      server={server}
      open={dialog === 'op'}
      title={m['app.servers.players.dialog.op_title']({ name })}
      description={m['app.servers.players.dialog.op_description']()}
      confirmLabel={m['app.servers.players.action.op']()}
      destructive={false}
      change={{ action: 'op' }}
    />
  );
}

function ChangeDialog({
  server,
  change,
  onClosed,
  ...dialog
}: {
  server: Server;
  open: boolean;
  title: string;
  description: string;
  confirmLabel: string;
  destructive?: boolean;
  change: PlayerChange;
  onClosed?: () => void;
  children?: ReactNode;
}) {
  const { player, close } = usePlayerDialog();
  const request = useChangePlayer(server, true);
  const done = () => {
    close();
    request.reset();
    onClosed?.();
  };

  return (
    <ConfirmDialog
      {...dialog}
      onOpenChange={(next) => !next && done()}
      pending={request.isPending}
      error={request.error}
      onConfirm={() => {
        if (!player) return;
        request.mutate({ player: player.name, change }, { onSuccess: done });
      }}
    />
  );
}

export function WhitelistDialog({
  server,
  players,
}: {
  server: Server;
  players: Player[];
}) {
  const id = useId();
  const { dialog, close } = usePlayerDialog();
  const request = useSetWhitelist(server, true);
  const [adding, setAdding] = useState(true);
  const names = players
    .filter((player) => player.onlineSince && lacksAccess(player))
    .map(({ name }) => name);
  const done = () => {
    close();
    request.reset();
    setAdding(true);
  };

  return (
    <ConfirmDialog
      open={dialog === 'whitelist'}
      onOpenChange={(next) => !next && done()}
      title={m['app.servers.players.whitelist.confirm_title']()}
      description={m['app.servers.players.whitelist.confirm_description']({
        names: formatList(names),
        count: names.length,
      })}
      confirmLabel={m['app.servers.players.whitelist.confirm']()}
      destructive={false}
      pending={request.isPending}
      error={request.error}
      onConfirm={() =>
        request.mutate(
          { enabled: true, allow: adding ? names : [] },
          { onSuccess: done },
        )
      }
    >
      <Label htmlFor={id} className="font-normal">
        <Checkbox
          id={id}
          checked={adding}
          onCheckedChange={(next) => setAdding(next === true)}
        />
        {m['app.servers.players.whitelist.confirm_add']()}
      </Label>
    </ConfirmDialog>
  );
}

export function ReasonField({
  value,
  onChange,
}: {
  value: string;
  onChange: (reason: string) => void;
}) {
  const id = useId();
  return (
    <Field>
      <FieldLabel htmlFor={id}>
        {m['app.servers.players.dialog.reason']()}
      </FieldLabel>
      <Input
        id={id}
        value={value}
        maxLength={MAX_REASON_CHARS}
        placeholder={m['app.servers.players.dialog.reason_hint']()}
        autoComplete="off"
        onChange={(event) => onChange(event.target.value)}
      />
    </Field>
  );
}
