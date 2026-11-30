// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { subscribe } from '#/wire/client';
import { table } from '../table';

export interface Changed {
  id: bigint;
}

export function onSampleChanged(handler: (event: Changed) => void): () => void {
  return subscribe(table, 'test:shapes/on-sample-changed', handler);
}
