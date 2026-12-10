import { vi } from 'vitest';
import type { Environment } from '../src/shared/protocol';

export const environment: Environment = {
  appearance: 'light',
  locale: 'en',
  direction: 'ltr',
  messages: {
    'page.title': 'Servers',
    'servers.one': '{count} server',
    'servers.other': '{count} servers',
  },
  fallback: { locale: 'en', messages: { 'only.default': 'from the default' } },
};

export const until = (check: () => void) =>
  vi.waitFor(check, { timeout: 4000 });
