import type { SyncKind } from '@/api/instance';
import { m } from '@/paraglide/messages.js';

export const syncLabel = (kind: SyncKind) =>
  m[`app.instances.sync.kind.${kind}.label`]();

export const syncHint = (kind: SyncKind) =>
  m[`app.instances.sync.kind.${kind}.hint`]();
