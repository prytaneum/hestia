import {
  MutationCache,
  QueryCache,
  QueryClient,
  type QueryKey,
} from '@tanstack/react-query';

import { logger } from '@/lib/log';
import { notify } from '@/lib/notify';
import {
  CONNECTION_LOST,
  type HestiaError,
  NOT_FOUND,
  OFFLINE,
  TIMEOUT,
  TRANSPORT,
  UNAUTHORIZED,
} from '../../api';
import { scopedToEntry } from './keys';

const log = logger('query');

const TRANSPORT_CODES = new Set([TRANSPORT, CONNECTION_LOST, TIMEOUT, OFFLINE]);
const silent = (error: HestiaError) =>
  error.code === UNAUTHORIZED || TRANSPORT_CODES.has(error.code);

const silentQuery = (error: HestiaError) =>
  silent(error) || error.info?.kind === 'plugin_disabled';

const silentMutation = (error: HestiaError) =>
  error.code !== OFFLINE && silent(error);

const vanished = (error: HestiaError, key: QueryKey) =>
  error.code === NOT_FOUND && scopedToEntry(key);

declare module '@tanstack/react-query' {
  interface Register {
    defaultError: HestiaError;
  }
}

export const queryClient = new QueryClient({
  queryCache: new QueryCache({
    onError: (error, query) => {
      const quiet = silentQuery(error) || vanished(error, query.queryKey);
      log[quiet ? 'debug' : 'warn'](
        { key: query.queryHash, code: error.code },
        `query failed: ${error.message}`,
      );
      if (query.meta?.silent || quiet) return;
      notify.failure(error, { id: `query:${query.queryHash}` });
    },
  }),
  mutationCache: new MutationCache({
    onError: (error, _vars, _ctx, mutation) => {
      if (mutation.meta?.job || mutation.meta?.notify === false) return;
      log.warn(
        { key: mutation.options.mutationKey?.join('.'), code: error.code },
        `mutation failed: ${error.message}`,
      );
      if (silentMutation(error)) return;
      notify.failure(error, { id: `mutation:${mutation.mutationId}` });
    },
  }),
  defaultOptions: {
    queries: {
      // The daemon is a local socket: the webview's online/offline signal says nothing about it.
      networkMode: 'always',
      retry: false,
      // react-query refetches an errored query on mount, and a data-less fetch reads as `pending`:
      // pages swap to skeletons, observers remount, and it loops.
      retryOnMount: false,
      staleTime: 30_000,
      refetchOnWindowFocus: false,
      refetchOnReconnect: false,
    },
    mutations: {
      networkMode: 'always',
      retry: false,
    },
  },
});

export function invalidate(key: QueryKey): void {
  void queryClient.invalidateQueries({ queryKey: key });
}
