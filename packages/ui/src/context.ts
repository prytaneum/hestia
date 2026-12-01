import { createContext, useContext as useReactContext } from 'react';
import type { Entry, Environment } from './protocol';

export interface Context {
  appearance: Environment['appearance'];
  locale: string;
  direction: Environment['direction'];
  entry: Entry | null;
}

export const ContextProvider = createContext<Context | null>(null);

const views = new WeakMap<Context, string>();

/** Records which root a context was made for; a request names its entry through it. */
export function claim(context: Context, root: string): Context {
  views.set(context, root);
  return context;
}

export const rootOf = (context: Context): string | null =>
  views.get(context) ?? null;

export function useContext(): Context {
  const context = useReactContext(ContextProvider);
  if (!context) throw new Error('useContext needs a component Hestia renders');
  return context;
}
