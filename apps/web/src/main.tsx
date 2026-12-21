import { QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider } from '@tanstack/react-router';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { registerBuiltins } from './app/register-builtins';
import { LocaleProvider } from './hooks/locale';
import { installGlobalErrorLogging } from './lib/global-errors';
import { queryClient, trackWindowFocus } from './lib/query-client';
import { getRouter } from './router';
import './styles.css';

installGlobalErrorLogging();
registerBuiltins();
trackWindowFocus();

const router = getRouter();

const rootElement = document.getElementById('app');
if (rootElement && !rootElement.innerHTML) {
  createRoot(rootElement).render(
    <StrictMode>
      <QueryClientProvider client={queryClient}>
        <LocaleProvider>
          <RouterProvider router={router} />
        </LocaleProvider>
      </QueryClientProvider>
    </StrictMode>,
  );
}
