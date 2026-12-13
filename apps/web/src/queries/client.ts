/**
 * The one `QueryClient` the app runs on — a module singleton so code outside
 * React can reach it without a context.
 */
import { QueryClient } from '@tanstack/react-query';

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      // The backend is local IPC, not HTTP: the webview's online/offline
      // signal is meaningless here, and failures are not transient blips.
      networkMode: 'always',
      retry: false,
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
