import type { Environment } from '../shared/protocol';

export const DEFAULT_ENVIRONMENT: Environment = {
  appearance: 'light',
  locale: 'en',
  direction: 'ltr',
  messages: {},
  fallback: { locale: 'en', messages: {} },
};

let current = DEFAULT_ENVIRONMENT;
const listeners = new Set<() => void>();

export const environment = () => current;

export function setEnvironment(next: Environment) {
  current = next;
  for (const listener of listeners) listener();
}

export function watchEnvironment(listener: () => void) {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}
