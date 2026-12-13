import { createRouter as createTanStackRouter } from '@tanstack/react-router';

import { logger } from './lib/logger';
import { queryClient } from './lib/query-client';
import { routeTree } from './routeTree.gen';

const log = logger.child({ scope: 'router' });

export function getRouter() {
  return createTanStackRouter({
    routeTree,
    context: { queryClient },
    scrollRestoration: true,
    defaultPreload: 'intent',
    defaultPreloadStaleTime: 0,
    defaultOnCatch: (err, info) =>
      log.error(
        { err, componentStack: info.componentStack },
        'render error caught by boundary',
      ),
  });
}

declare module '@tanstack/react-router' {
  interface Register {
    router: ReturnType<typeof getRouter>;
  }
}
