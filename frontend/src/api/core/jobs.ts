import { logger } from '@/lib/log';
import type { Channels, Jobs } from '../types/channels';
import { onDaemonEvent } from './events';
import { HANDLER_ERROR, HestiaError, request } from './ipc';

const log = logger('job');

export const JOB_TOPIC = 'job';

let counter = 0;

export function jobId(prefix: string): string {
  counter += 1;
  return `${prefix}-${Date.now().toString(36)}-${counter}`;
}

export class JobCancelled extends Error {
  constructor(readonly id: string) {
    super('cancelled');
    this.name = 'JobCancelled';
  }
}

export class JobInterrupted extends Error {
  constructor(readonly id: string) {
    super('interrupted');
    this.name = 'JobInterrupted';
  }
}

export interface JobRun {
  id: string;
  signal?: AbortSignal;
}

type JobChannel = keyof Jobs & keyof Channels;

export type JobParams<K extends JobChannel> = Omit<Channels[K]['params'], 'id'>;

export async function runJob<K extends JobChannel>(
  channel: K,
  params: JobParams<K>,
  job: JobRun,
): Promise<Jobs[K]['done']> {
  const { id, signal } = job;
  let resolveOutcome!: (done: Jobs[K]['done']) => void;
  let rejectOutcome!: (error: Error) => void;
  const outcome = new Promise<Jobs[K]['done']>((resolve, reject) => {
    resolveOutcome = resolve;
    rejectOutcome = reject;
  });

  let settled = false;
  signal?.addEventListener(
    'abort',
    () => {
      if (settled) return;
      settled = true;
      rejectOutcome(signal.reason);
    },
    { once: true },
  );
  const off = await onDaemonEvent((event) => {
    if (settled || event.topic !== JOB_TOPIC || event.payload.id !== id) return;
    const { payload } = event;
    switch (payload.state) {
      case 'done':
        settled = true;
        resolveOutcome(payload);
        break;
      case 'cancelled':
        settled = true;
        log.debug({ id }, 'job cancelled');
        rejectOutcome(new JobCancelled(id));
        break;
      case 'failed': {
        settled = true;
        log.warn({ id, kind: payload.error.kind }, 'job failed');
        rejectOutcome(
          new HestiaError(HANDLER_ERROR, payload.error.kind, payload.error),
        );
        break;
      }
    }
  });

  try {
    log.debug({ id, channel }, 'job started');
    await request(channel, { ...params, id });
    return await outcome;
  } finally {
    off();
  }
}
