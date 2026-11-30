import type { Environment } from './protocol';

const EMPTY: Environment = {
  appearance: 'light',
  locale: 'en',
  direction: 'ltr',
  messages: {},
  fallback: { locale: 'en', messages: {} },
};

let current = EMPTY;
let version = 0;
const listeners = new Set<() => void>();

export const environment = () => current;

export const environmentVersion = () => version;

export function setEnvironment(next: Environment) {
  current = next;
  version += 1;
  for (const listener of listeners) listener();
}

export function watchEnvironment(listener: () => void) {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}
