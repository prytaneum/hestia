import { CheckIcon, CopyIcon, XIcon } from '@phosphor-icons/react';
import { useCallback, useId } from 'react';

import type { Ban, Player, Server } from '@/api/server';
import type { Action } from '@/components/action-items';
import { Stat } from '@/components/detail/stat';
import { StatusDot } from '@/components/status-dot';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import { PlayerPreview } from '@/features/skins';
import { useCopy } from '@/hooks/use-copy';
import { useMinuteTick } from '@/hooks/use-minute-tick';
import { useShortcut } from '@/hooks/use-shortcut';
import { formatHours, formatMoment } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import {
  banSourceLabel,
  locationLabel,
  presenceLabel,
  presenceTime,
} from '../model/players';
import { usePlayerDetails } from '../queries/players';
import { usePlayerActions } from './players-actions';
import { OperatorMark } from './players-list';

export function PlayersPanel({
  server,
  player,
  whitelist,
  onClose,
}: {
  server: Server;
  player: Player;
  whitelist: boolean;
  onClose: () => void;
}) {
  const { changing, allow, op, kick, ban, pardon } = usePlayerActions(
    server,
    player,
  );
  useShortcut(
    'Escape',
    useCallback(
      (event) => {
        if (!(event.target instanceof HTMLInputElement)) onClose();
      },
      [onClose],
    ),
  );

  return (
    <aside
      aria-label={player.name}
      className="flex w-66 shrink-0 flex-col border border-border"
    >
      <div className="flex min-h-0 flex-1 flex-col overflow-y-auto">
        <div className="relative min-h-44 flex-1 bg-card">
          <PlayerPreview uuid={player.uuid} className="absolute inset-0" />
          {!player.ban && (
            <Badge variant="outline" className="absolute top-2.5 left-2.5">
              {player.onlineSince && <StatusDot tone="on" />}
              {player.onlineSince
                ? presenceLabel.online()
                : presenceLabel.offline()}
            </Badge>
          )}
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={m['app.action.close']()}
            title={m['app.action.close']()}
            className="absolute top-2 right-2 text-muted-foreground"
            onClick={onClose}
          >
            <XIcon />
          </Button>
        </div>

        <div className="flex flex-col gap-2 p-3">
          <div className="flex h-7 items-center gap-2">
            <span className="truncate text-sm font-semibold select-text">
              {player.name}
            </span>
            {player.operator && <OperatorMark />}
            {player.uuid && <CopyUuid uuid={player.uuid} />}
          </div>
          {player.ban && <BanNote ban={player.ban} />}
          <PlayerStats server={server} player={player} />
        </div>

        {!player.ban && (
          <div className="flex flex-col gap-3 border-t border-border p-3">
            <AccessSwitch
              label={m['app.servers.players.whitelisted']()}
              hint={
                !whitelist
                  ? m['app.servers.players.panel.whitelist_unused']()
                  : player.operator && !player.whitelisted
                    ? m['app.servers.players.panel.joins_operator']()
                    : m['app.servers.players.panel.joins']()
              }
              checked={
                changing === 'allow' ||
                (player.whitelisted && changing !== 'disallow')
              }
              action={allow}
            />
            <AccessSwitch
              label={m['app.servers.players.operator']()}
              hint={m['app.servers.players.panel.operator_hint']()}
              checked={player.operator && changing !== 'deop'}
              action={op}
            />
          </div>
        )}
      </div>
      <div className="flex gap-2 border-t border-border p-3">
        {player.ban ? (
          <PanelButton action={pardon} />
        ) : (
          <>
            {player.onlineSince && <PanelButton action={kick} />}
            <PanelButton action={ban} />
          </>
        )}
      </div>
    </aside>
  );
}

function CopyUuid({ uuid }: { uuid: string }) {
  const { copied, copy } = useCopy();
  const label = copied
    ? m['app.servers.players.panel.uuid_copied']()
    : m['app.servers.players.panel.copy_uuid']();

  return (
    <Button
      variant="ghost"
      size="icon-sm"
      aria-label={label}
      title={label}
      className="ml-auto text-muted-foreground"
      onClick={() => void copy(uuid)}
    >
      {copied ? <CheckIcon /> : <CopyIcon />}
    </Button>
  );
}

function BanNote({ ban }: { ban: Ban }) {
  const source = banSourceLabel(ban);
  return (
    <div className="flex flex-col gap-0.5 bg-destructive/10 p-2.5 text-xs">
      <span className="font-medium text-destructive">
        {presenceLabel.banned()}
      </span>
      <span className="wrap-break-word select-text">
        {ban.reason ?? m['app.servers.players.ban.no_reason']()}
      </span>
      {source && <span className="text-muted-foreground">{source}</span>}
      {ban.expires && (
        <span className="text-muted-foreground">
          {m['app.servers.players.ban.until']({
            date: formatMoment(ban.expires),
          })}
        </span>
      )}
    </div>
  );
}

function PlayerStats({ server, player }: { server: Server; player: Player }) {
  useMinuteTick();
  const details = usePlayerDetails(server, player.name).data;

  return (
    <div>
      <Stat
        label={
          player.onlineSince
            ? m['app.servers.players.panel.online_for']()
            : m['app.servers.players.panel.last_seen']()
        }
        value={presenceTime(player)}
      />
      {details?.playSeconds != null && (
        <Stat
          label={m['app.servers.players.panel.play_time']()}
          value={formatHours(details.playSeconds)}
        />
      )}
      {details?.deaths != null && (
        <Stat
          label={m['app.servers.players.panel.deaths']()}
          value={details.deaths}
        />
      )}
      {details?.location && (
        <Stat
          label={m['app.servers.players.panel.location']()}
          value={
            <span
              title={m['app.servers.players.panel.location_hint']()}
              className="select-text"
            >
              {locationLabel(details.location)}
            </span>
          }
        />
      )}
    </div>
  );
}

function AccessSwitch({
  label,
  hint,
  checked,
  action,
}: {
  label: string;
  hint: string;
  checked: boolean;
  action: Action;
}) {
  const id = useId();
  return (
    <div className="flex items-center gap-3">
      <label htmlFor={id} className="flex min-w-0 flex-1 flex-col text-xs">
        <span className="font-medium">{label}</span>
        <span className="text-muted-foreground">{hint}</span>
      </label>
      <Switch
        id={id}
        size="sm"
        checked={checked}
        disabled={action.disabled}
        onCheckedChange={action.onSelect}
      />
    </div>
  );
}

function PanelButton({
  action: { label, icon: ActionIcon, onSelect, disabled, destructive },
}: {
  action: Action;
}) {
  return (
    <Button
      variant={destructive ? 'destructive' : 'outline'}
      className="flex-1"
      disabled={disabled}
      onClick={onSelect}
    >
      <ActionIcon data-icon="inline-start" />
      {label}
    </Button>
  );
}
