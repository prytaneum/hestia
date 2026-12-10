import { createContext, useContext as useReactContext } from 'react';
import type { Entry, Environment } from '../shared/protocol';

export interface Context {
  appearance: Environment['appearance'];
  locale: string;
  direction: Environment['direction'];
  entry: Entry | null;
}

export const ContextProvider = createContext<Context | null>(null);

export const RootContext = createContext<string | null>(null);

export function useContext(): Context {
  const context = useReactContext(ContextProvider);
  if (!context) throw new Error('useContext needs a component Hestia renders');
  return context;
}
