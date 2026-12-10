// Generated from the WIT by cargo xtask wire. Do not edit.
import { subscribe, uses } from '#/wire/client';
import { table } from '../table';
import type { Entry } from './types';
export type { Entry } from './types';

uses(table, 'hestia:content');

export function onContentChanged(handler: (event: Entry) => void): () => void {
  return subscribe(table, 'hestia:content/on-content-changed', handler);
}
