import {
  focusManager,
  MutationCache,
  QueryCache,
  QueryClient,
} from '@tanstack/react-query';
import type { NavigateOptions } from '@tanstack/react-router';

import type { ContentKind } from '@/api/content';
import { windowApi } from '@/api/native/window';

import { errorMessage, logError } from './errors';
import { notify } from './notify';

declare module '@tanstack/react-query' {
  interface Register {
    mutationMeta: {
      inlineError?: boolean;
      page?: (kind?: ContentKind) => NavigateOptions;
    };
  }
}

export const queryClient = new QueryClient({
  queryCache: new QueryCache({ onError: logError }),
  mutationCache: new MutationCache({
    onError: (error, _variables, _result, mutation) => {
      logError(error);
      if (!mutation.meta?.inlineError) {
        notify({ title: errorMessage(error), level: 'error' });
      }
    },
  }),
  defaultOptions: {
    queries: {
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

export function trackWindowFocus() {
  if (!windowApi.available) return;
  focusManager.setEventListener((setFocused) => {
    const unlisten = windowApi.onFocusChanged(setFocused);
    return () => {
      unlisten.then((stop) => stop());
    };
  });
}
