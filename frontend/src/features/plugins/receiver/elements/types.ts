import type { definitions, Handlers, Infer, Name } from '@hestia/ui/host';
import { createContext, type ReactNode } from 'react';
import { NOTHING_SERVED, type Served } from '../../frame/frame';

type Definitions = typeof definitions;

export interface Anchor {
  'data-remote': string;
}

export type Drawn<N extends Name> = Infer<Definitions[N]['props']> &
  Handlers<Definitions[N]['events']> &
  (Definitions[N]['children'] extends true
    ? { children?: ReactNode }
    : unknown) & { anchor: Anchor };

/** The plugin's name, which host chrome shows wherever the plugin's own words could pass for Hestia's. */
export const Source = createContext('');

export const SourceIcon = createContext<string | undefined>(undefined);

/** The plugin whose frame drew the tree and the bundle it runs, which is what its images and pages are fetched as. */
export interface PluginBundleValue {
  readonly plugin: string;
  readonly digest: string;
  readonly served: Served;
  join(frame: HTMLIFrameElement, onRefused: () => void): () => void;
}

export const PluginBundle = createContext<PluginBundleValue>({
  plugin: '',
  digest: '',
  served: NOTHING_SERVED,
  join: () => () => {},
});
