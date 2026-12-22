import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useCallback, useEffect } from 'react';

import {
  type ConsoleRequest,
  type ServerRef,
  serverStreamApi,
} from '@/api/server';
import { toAppError } from '@/lib/errors';
import { logger } from '@/lib/logger';

import {
  applyUpdate,
  type ConsoleState,
  EMPTY_CONSOLE,
} from '../model/console';
import { consoleQuery } from './options';

const log = logger.child({ scope: 'server-console' });

export function useConsoleStream({ remote, id }: ServerRef) {
  const queryClient = useQueryClient();

  useEffect(() => {
    const { queryKey } = consoleQuery({ remote, id });
    let active = true;
    let fresh = true;
    const update = (change: (state: ConsoleState) => ConsoleState) =>
      queryClient.setQueryData(queryKey, (prev = EMPTY_CONSOLE) =>
        change(prev),
      );

    const opened = serverStreamApi.openConsole({ remote, id }, (message) => {
      if (!active) return;
      const replaces = fresh && message.type === 'logs';
      if (replaces) fresh = false;
      if (message.type === 'disconnected') {
        log.warn({ remote, id, code: message.error.code }, 'console lost');
      }
      update((state) =>
        applyUpdate(replaces ? { ...state, lines: [] } : state, message),
      );
    });
    opened.then(
      (stream) => {
        log.debug({ remote, id, stream }, 'console opened');
        if (active) update((state) => ({ ...state, stream }));
      },
      (error) => {
        log.warn(
          { remote, id, code: toAppError(error).code },
          'console unavailable',
        );
        if (active) {
          update((state) => ({ ...state, error: toAppError(error) }));
        }
      },
    );

    return () => {
      active = false;
      update((state) => ({
        ...state,
        stream: null,
        live: false,
        completion: null,
      }));
      opened.then(serverStreamApi.close).catch(() => undefined);
    };
  }, [queryClient, remote, id]);
}

export function useConsole({ remote, id }: ServerRef) {
  const state = useQuery(consoleQuery({ remote, id })).data ?? EMPTY_CONSOLE;
  const { stream } = state;
  const send = useCallback(
    (request: ConsoleRequest) => {
      if (stream === null) return;
      serverStreamApi
        .sendConsole(stream, request)
        .catch((error) =>
          log.warn(
            { stream, code: toAppError(error).code },
            'console request failed',
          ),
        );
    },
    [stream],
  );
  return { ...state, send };
}
