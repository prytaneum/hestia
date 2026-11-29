import { createContext, useContext } from 'react';
import type { ContentHandlers, EntryTarget } from '../lib';

export interface ContentContext {
  entry: EntryTarget;
  handlers: ContentHandlers;
  packName: string;
  entryWorlds: string[];
  busy: boolean;
}

export const ContentCtx = createContext<ContentContext | null>(null);

export function useContent(): ContentContext {
  const ctx = useContext(ContentCtx);
  if (!ctx) throw new Error('useContent must be used within a ContentSection');
  return ctx;
}
