import {
  type QueryClient,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import {
  type PlayerChange,
  type Players,
  type Server,
  type ServerRef,
  serverPlayerApi,
} from '@/api/server';
import { useRemote } from '@/features/daemon';
import { useDebounced } from '@/hooks/use-debounced';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { changeNotice, onlineCount } from '../model/players';
import {
  playerDetailsQuery,
  playersQuery,
  profileQuery,
  propertiesQuery,
} from './options';

const LOOKUP_DELAY_MS = 350;

interface ChangeRequest {
  player: string;
  change: PlayerChange;
}

const refresh = (queryClient: QueryClient, server: ServerRef) =>
  queryClient.invalidateQueries(playersQuery(server));

export function useServerPlayers(server: Server) {
  const connected = useRemote(server.remote)?.state === 'connected';
  return useQuery({ ...playersQuery(server), enabled: connected });
}

export function usePlayerDetails(server: ServerRef, player: string) {
  return useQuery(playerDetailsQuery(server, player));
}

export function useFindProfile(name: string | null) {
  const settled = useDebounced(name, LOOKUP_DELAY_MS);
  const query = useQuery(profileQuery(settled));
  return settled === name ? query.data : undefined;
}

export function useOnlinePlayers(
  server: Server,
): (Pick<Players, 'max'> & { count: number }) | undefined {
  const players = useServerPlayers(server).data;
  return players?.tracked
    ? { count: onlineCount(players), max: players.max }
    : undefined;
}

export function useOnlinePlayerCount(server: Server): number | undefined {
  return useOnlinePlayers(server)?.count;
}

export function useChangePlayer(server: ServerRef, inlineError = false) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError },
    mutationFn: ({ player, change }: ChangeRequest) =>
      serverPlayerApi.change(server, player, change),
    onSuccess: (_, { player, change }) =>
      notify({ level: 'success', title: changeNotice(change, player) }),
    onSettled: () => refresh(queryClient, server),
  });
}

export function useSetWhitelist(server: ServerRef, inlineError = false) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError },
    mutationFn: async ({
      enabled,
      allow = [],
    }: {
      enabled: boolean;
      allow?: string[];
    }) => {
      for (const player of allow) {
        await serverPlayerApi.change(server, player, { action: 'allow' });
      }
      await serverPlayerApi.setWhitelist(server, enabled);
    },
    onSuccess: (_, { enabled }) =>
      notify({
        level: 'success',
        title: enabled
          ? m['app.servers.players.whitelist.turned_on']()
          : m['app.servers.players.whitelist.turned_off'](),
      }),
    onSettled: () => {
      queryClient.invalidateQueries(propertiesQuery(server));
      return refresh(queryClient, server);
    },
  });
}
