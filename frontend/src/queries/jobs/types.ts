import type { EntryKind, HestiaError } from '../../api';

export interface JobEntry {
  kind: EntryKind;
  id: string;
}

export type JobStatus =
  | 'running'
  | 'done'
  | 'failed'
  | 'cancelled'
  | 'interrupted';

export interface Job<TProgress = unknown> {
  id: string;
  channel: string;
  subject: JobEntry | null;
  target: string | null;
  origin: 'own' | 'foreign';
  status: JobStatus;
  progress: TProgress | null;
  done: unknown;
  error: HestiaError | null;
  startedAt: number;
  settledAt: number | null;
  background: boolean;
  ownsError: boolean;
}
