import { QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider } from '@tanstack/react-router';
import { MotionConfig } from 'motion/react';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { ErrorBoundary } from './components/layout/error-boundary';
import { watchOpenedArchives } from './features/instances/hooks';
import { recoverHungFrames } from './features/plugins/hang';
import { LocaleProvider } from './hooks/locale';
import { installCrashHandlers, rootErrorHandlers } from './lib/crash';
import { initDesktopShell } from './lib/desktop';
import { watchFileDrops } from './lib/file-drop';
import { log } from './lib/log';
import { loadImageToken } from './lib/remote-image';
import { reportBoot } from './lib/splash';
import { startUpdateNotices } from './queries/content-updates';
import { queryClient } from './queries/core/client';
import { startInvalidation } from './queries/core/invalidation';
import { startJobs } from './queries/jobs';
import { startSessionTracking } from './queries/sessions';
import { getRouter } from './router';
import './styles.css';

if (import.meta.env.DEV && !('__TAURI_INTERNALS__' in window)) {
  await (await import('./mock')).installBrowserMock();
}

await loadImageToken();
await recoverHungFrames();
installCrashHandlers();
log.info({ mode: import.meta.env.MODE }, 'ui starting');
initDesktopShell();
startInvalidation();
startJobs().catch(() => {});
watchOpenedArchives();
watchFileDrops();
startSessionTracking();
startUpdateNotices();
const router = getRouter();
reportBoot(router, queryClient);

const rootElement = document.getElementById('app');
if (rootElement && !rootElement.innerHTML) {
  createRoot(rootElement, rootErrorHandlers).render(
    <StrictMode>
      <ErrorBoundary>
        <QueryClientProvider client={queryClient}>
          <LocaleProvider>
            <MotionConfig reducedMotion="user">
              <RouterProvider router={router} />
            </MotionConfig>
          </LocaleProvider>
        </QueryClientProvider>
      </ErrorBoundary>
    </StrictMode>,
  );
}
