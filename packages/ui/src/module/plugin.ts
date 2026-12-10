import type { ComponentType } from 'react';
import type { Entry } from '../shared/protocol';
import { serve } from './runtime';

export interface Invocation {
  entry: Entry | null;
}

export interface Plugin {
  pages?: Record<string, ComponentType>;
  widgets?: Record<string, ComponentType>;
  actions?: Record<string, (invocation: Invocation) => void | Promise<void>>;
}

/** Registers what the module contributes; inside a Hestia frame it also starts serving the host. */
export function definePlugin<T extends Plugin>(plugin: T): T {
  if ('importScripts' in globalThis) serve(plugin, globalThis);
  return plugin;
}
