import {
  ArrowCounterClockwiseIcon,
  CrownSimpleIcon,
  ListChecksIcon,
  ProhibitIcon,
  SignOutIcon,
} from '@phosphor-icons/react';

import type { Player, PlayerChange, Server } from '@/api/server';
import type { Action } from '@/components/action-items';
import { m } from '@/paraglide/messages.js';

import { isSettling } from '../model/status';
import { useChangePlayer } from '../queries/players';
import { playerStore } from '../store';

export function usePlayerActions(server: Server, player: Player) {
  const change = useChangePlayer(server);
  const disabled = change.isPending || isSettling(server.status);
  const { name, operator, whitelisted } = player;
  const request = (action: Exclude<PlayerChange['action'], 'kick' | 'ban'>) =>
    change.mutate({ player: name, change: { action } });

  return {
    changing: change.isPending ? change.variables.change.action : null,
    allow: {
      id: 'allow',
      label: whitelisted
        ? m['app.servers.players.action.disallow']()
        : m['app.servers.players.action.allow'](),
      icon: ListChecksIcon,
      onSelect: () => request(whitelisted ? 'disallow' : 'allow'),
      disabled,
    } satisfies Action,
    op: {
      id: 'op',
      label: operator
        ? m['app.servers.players.action.deop']()
        : m['app.servers.players.action.op'](),
      icon: CrownSimpleIcon,
      onSelect: () =>
        operator ? request('deop') : playerStore.actions.open('op', player),
      disabled,
    } satisfies Action,
    kick: {
      id: 'kick',
      label: m['app.servers.players.action.kick'](),
      icon: SignOutIcon,
      onSelect: () => playerStore.actions.open('kick', player),
      disabled,
    } satisfies Action,
    ban: {
      id: 'ban',
      label: m['app.servers.players.action.ban'](),
      icon: ProhibitIcon,
      onSelect: () => playerStore.actions.open('ban', player),
      disabled,
      destructive: true,
    } satisfies Action,
    pardon: {
      id: 'pardon',
      label: m['app.servers.players.action.pardon'](),
      icon: ArrowCounterClockwiseIcon,
      onSelect: () => request('pardon'),
      disabled,
    } satisfies Action,
  };
}
