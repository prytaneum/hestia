import type { QueryClient } from '@tanstack/react-query';
import { invoke } from '@tauri-apps/api/core';

import type { getRouter } from '@/router';

type Stage = 'interface' | 'library';

function report(stage: Stage): void {
  invoke('splash_stage', { stage }).catch(() => {});
}

/**
 * Resolves once a query has been mounted and nothing is fetching. The check
 * waits a macrotask after each cache event, so a render the event caused has
 * committed and its own queries have started before the cache counts as quiet.
 * Timers, not frames: the window is hidden until the shell reveals it, and a
 * hidden webview never runs `requestAnimationFrame`.
 */
function settled(queryClient: QueryClient): Promise<void> {
  const cache = queryClient.getQueryCache();
  return new Promise((resolve) => {
    let pending = false;
    const check = () => {
      pending = false;
      const mounted = cache.getAll().some((query) => query.getObserversCount());
      if (mounted && queryClient.isFetching() === 0) {
        unsubscribe();
        resolve();
      }
    };
    const schedule = () => {
      if (pending) return;
      pending = true;
      window.setTimeout(check, 0);
    };
    const unsubscribe = cache.subscribe(schedule);
    schedule();
  });
}

/**
 * Reports the webview's boot stages to the launch splash: the first route has
 * rendered, then the queries that route mounted have settled.
 */
export function reportBoot(
  router: ReturnType<typeof getRouter>,
  queryClient: QueryClient,
): void {
  const unsubscribe = router.subscribe('onRendered', () => {
    unsubscribe();
    report('interface');
    settled(queryClient).then(() => report('library'));
  });
}
