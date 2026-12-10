import { MutationObserver, QueryObserver } from '@tanstack/react-query';
import { beforeAll, describe, expect, it, vi } from 'vitest';
import type { Catalogue } from '@/api';
import { connection, publish } from '@/mock/bus';
import { queryClient } from '@/queries/core/client';
import { startInvalidation } from '@/queries/core/invalidation';
import {
  pluginCatalogueQueries,
  pluginMutations,
  pluginQueries,
} from '@/queries/plugin';
import { installFakeDaemon } from '../../support';

const empty: Catalogue = { entries: [], revoked: [], failed: [], stale: [] };

beforeAll(async () => {
  installFakeDaemon();
  await startInvalidation();
});

async function watched(
  act: (counts: { browsed: number; listed: number }) => Promise<void>,
): Promise<{ browsed: number; listed: number }> {
  const counts = { browsed: 0, listed: 0 };
  const stop = [
    new QueryObserver(queryClient, {
      ...pluginCatalogueQueries.browse(),
      queryFn: async () => {
        counts.browsed += 1;
        return empty;
      },
    }).subscribe(() => {}),
    new QueryObserver(queryClient, {
      ...pluginQueries.list(),
      queryFn: async () => {
        counts.listed += 1;
        return [];
      },
    }).subscribe(() => {}),
  ];
  try {
    await vi.waitFor(() => {
      expect(queryClient.isFetching()).toBe(0);
      expect([counts.browsed, counts.listed]).toEqual([1, 1]);
    });
    await act(counts);
    return { ...counts };
  } finally {
    for (const unsubscribe of stop) unsubscribe();
    queryClient.clear();
  }
}

const SWEEPS: [string, () => void | Promise<unknown>][] = [
  [
    'a changed{plugins} event',
    () => publish('changed', { scope: 'plugins', ids: [] }),
  ],
  ['a reconnect', () => connection('connected')],
  [
    'a plugin mutation',
    () =>
      new MutationObserver(queryClient, {
        ...pluginMutations.remove('log-kit'),
        mutationFn: async () => {},
      }).mutate(),
  ],
];

const REPOSITORY_CHANGES: [string, boolean, number][] = [
  ['a successful repository add', true, 2],
  ['a failed repository add', false, 1],
];

describe('the plugin catalogue query', () => {
  it.each(SWEEPS)(
    'is not fetched again by %s, though the plugin list is',
    async (_name, sweep) => {
      const counts = await watched(async (seen) => {
        await sweep();
        await vi.waitFor(() => expect(seen.listed).toBe(2));
      });

      expect(counts.browsed).toBe(1);
    },
  );

  it.each(REPOSITORY_CHANGES)(
    'the catalogue is stale only after a success: %s',
    async (_name, succeeds, browsed) => {
      const counts = await watched(async (seen) => {
        const add = new MutationObserver(queryClient, {
          ...pluginMutations.addRepository(),
          mutationFn: async () => {
            if (!succeeds) throw new Error('refused');
            return {} as never;
          },
        });
        await add
          .mutate({ link: 'https://example.test/index.json', signer: 'f' })
          .catch(() => {});
        await vi.waitFor(() => expect(seen.listed).toBe(2));
      });

      expect(counts.browsed).toBe(browsed);
    },
  );
});
