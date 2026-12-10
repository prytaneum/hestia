import { QueryObserver } from '@tanstack/react-query';
import { describe, expect, it } from 'vitest';
import type { PluginUpdatesResult } from '@/api';
import { queryClient } from '@/queries/core/client';
import { keys } from '@/queries/core/keys';
import { pluginQueries } from '@/queries/plugin';

const found: PluginUpdatesResult = { updates: [], revoked: [], failed: [] };

describe('the plugin update check', () => {
  it('runs only when asked, not when the plugins sweep marks it stale', async () => {
    let checks = 0;
    const observer = new QueryObserver(queryClient, {
      ...pluginQueries.updates(),
      queryFn: async () => {
        checks += 1;
        return found;
      },
    });
    const unsubscribe = observer.subscribe(() => {});

    await queryClient.invalidateQueries({ queryKey: keys.plugins.all });
    expect(checks).toBe(0);

    await observer.refetch();
    expect(checks).toBe(1);
    await queryClient.invalidateQueries({ queryKey: keys.plugins.all });
    expect(checks).toBe(1);
    unsubscribe();
  });
});
