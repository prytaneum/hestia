import type { QueryKey } from '@tanstack/react-query';
import { logger } from '@/lib/log';
import { notify, type Outcome as Toast } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';
import type { EntryKind, JobRun, Jobs, Topics } from '../../api';
import {
  HANDLER_ERROR,
  HestiaError,
  JobCancelled,
  JobInterrupted,
  job as jobApi,
  jobId,
  onConnectionChange,
  onTopic,
  TRANSPORT,
} from '../../api';
import { invalidate } from '../client';
import { entryName, jobTitle } from './title';

const log = logger('jobs');

export interface JobEntry {
  kind: EntryKind;
  id: string;
}

export interface JobMeta {
  channel: keyof Jobs;
  subject?: JobEntry;
  target?: string;
}

export type JobStatus =
  | 'running'
  | 'done'
  | 'failed'
  | 'cancelled'
  | 'interrupted';

type Outcome =
  | { status: 'done'; done: unknown }
  | { status: 'failed'; error: HestiaError }
  | { status: 'cancelled' }
  | { status: 'interrupted' };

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

const MAX_SETTLED = 50;

export type JobOutcome = Omit<Toast, 'id'>;

interface JobOptions<TData> {
  invalidates?: QueryKey[];
  notify?: (done: TData) => JobOutcome | null;
  retry?: () => void;
}

interface Own {
  sweep: QueryKey[];
  notify?: (done: unknown) => JobOutcome | null;
  retry?: () => void;
  abort: AbortController;
}

const jobs = new Map<string, Job>();
const owned = new Map<string, Own>();
const listeners = new Set<() => void>();
let snapshot: Job[] = [];
let frame: number | null = null;

function emit(): void {
  if (frame !== null) {
    cancelAnimationFrame(frame);
    frame = null;
  }
  snapshot = [...jobs.values()];
  for (const listener of listeners) listener();
}

// useSyncExternalStore re-renders every subscriber synchronously per emit; per-file download progress
// outpaces React's commits and trips "Maximum update depth exceeded", so progress paints once per frame.
function emitNextFrame(): void {
  if (frame !== null) return;
  frame = requestAnimationFrame(() => {
    frame = null;
    emit();
  });
}

export function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function patch(id: string, changes: Partial<Job>, coalesce = false): void {
  const job = jobs.get(id);
  if (!job) return;
  jobs.set(id, { ...job, ...changes });
  if (coalesce) emitNextFrame();
  else emit();
}

function pruneSettled(): void {
  const settled = [...jobs.values()].filter((job) => job.status !== 'running');
  for (const job of settled.slice(
    0,
    Math.max(0, settled.length - MAX_SETTLED),
  )) {
    jobs.delete(job.id);
  }
}

function asHestiaError(error: unknown): HestiaError {
  return error instanceof HestiaError
    ? error
    : new HestiaError(TRANSPORT, String(error));
}

function register(job: Job): void {
  jobs.set(job.id, job);
  pruneSettled();
  emit();
}

function settle(id: string, outcome: Outcome): void {
  const job = jobs.get(id);
  if (job?.status !== 'running') return;
  log.debug(
    { id, channel: job.channel, status: outcome.status },
    'job settled',
  );
  const own = owned.get(id);
  owned.delete(id);
  const settled = { ...job, ...outcome, settledAt: Date.now() };
  jobs.set(id, settled);
  emit();
  if (outcome.status === 'interrupted')
    own?.abort.abort(new JobInterrupted(id));
  for (const key of own?.sweep ?? []) invalidate(key);
  announce(settled, outcome, own);
}

function announce(job: Job, outcome: Outcome, own: Own | undefined): void {
  const id = `job:${job.id}`;
  const title = jobTitle(job, entryName(job.subject));
  const watched = !job.background;
  if (outcome.status === 'interrupted') {
    notify.warning(m['app.jobs.interrupted']({ title }), {
      id,
      description: m['app.jobs.interrupted_detail'](),
      quiet: true,
    });
    return;
  }
  if (outcome.status === 'failed') {
    notify.failure(outcome.error, {
      id,
      title: m['app.jobs.failed_title']({ title }),
      action: own?.retry && {
        label: m['app.toast.retry'](),
        onClick: own.retry,
      },
      quiet: !own || (watched && job.ownsError),
    });
    return;
  }
  if (outcome.status !== 'done') return;
  const described = own?.notify?.(outcome.done);
  if (!described) return;
  const unrendered =
    !!described.warnings?.length ||
    (!job.ownsError && !!described.failures?.failed);
  notify.outcome({ ...described, id }, { quiet: watched && !unrendered });
}

function adopt(
  id: string,
  channel: string,
  subject: JobEntry | null,
  progress: unknown,
  startedAt: number,
): void {
  log.debug({ id, channel }, 'job adopted');
  register({
    id,
    channel,
    subject,
    target: null,
    origin: 'foreign',
    status: 'running',
    progress: progress ?? null,
    done: null,
    error: null,
    startedAt,
    settledAt: null,
    background: true,
    ownsError: false,
  });
}

function onJobEvent(event: Topics['job']): void {
  if (!jobs.has(event.id)) {
    adopt(event.id, event.channel, event.subject ?? null, null, Date.now());
  }
  switch (event.state) {
    case 'progress':
      if (jobs.get(event.id)?.status === 'running')
        patch(event.id, { progress: event }, true);
      break;
    case 'done':
      settle(event.id, { status: 'done', done: event });
      break;
    case 'cancelled':
      settle(event.id, { status: 'cancelled' });
      break;
    case 'failed':
      settle(event.id, {
        status: 'failed',
        error: new HestiaError(HANDLER_ERROR, event.error.kind, event.error),
      });
      break;
  }
}

async function hydrate(): Promise<void> {
  const requestedAt = Date.now();
  let listed: Awaited<ReturnType<typeof jobApi.list>>;
  try {
    listed = await jobApi.list();
  } catch (error) {
    log.warn({ error }, 'job list failed');
    return;
  }
  const live = new Set(listed.map((info) => info.id));
  for (const info of listed) {
    if (jobs.has(info.id)) continue;
    adopt(
      info.id,
      info.channel,
      info.subject ?? null,
      info.progress,
      info.startedUnix * 1000,
    );
  }
  for (const job of [...jobs.values()]) {
    if (
      job.status === 'running' &&
      !live.has(job.id) &&
      job.startedAt <= requestedAt
    ) {
      settle(job.id, { status: 'interrupted' });
    }
  }
}

export async function startJobs(): Promise<void> {
  await onTopic('job', onJobEvent);
  await onConnectionChange((state) => {
    if (state === 'connected') void hydrate();
  });
  await hydrate();
}

export interface JobHandle<TData> {
  id: string;
  result: Promise<TData>;
}

export function startJob<TData>(
  meta: JobMeta,
  run: (job: JobRun) => Promise<TData>,
  options: JobOptions<TData> = {},
): JobHandle<TData> {
  const id = jobId(meta.channel);
  log.debug({ id, channel: meta.channel }, 'job started');
  const abort = new AbortController();
  owned.set(id, {
    sweep: options.invalidates ?? [],
    notify: options.notify as Own['notify'],
    retry: options.retry,
    abort,
  });
  register({
    id,
    channel: meta.channel,
    subject: meta.subject ?? null,
    target: meta.target ?? null,
    origin: 'own',
    status: 'running',
    progress: null,
    done: null,
    error: null,
    startedAt: Date.now(),
    settledAt: null,
    background: true,
    ownsError: false,
  });

  const result = run({ id, signal: abort.signal }).then(
    (data) => {
      settle(id, { status: 'done', done: data });
      return data;
    },
    (error: unknown) => {
      settle(
        id,
        error instanceof JobCancelled
          ? { status: 'cancelled' }
          : { status: 'failed', error: asHestiaError(error) },
      );
      throw error;
    },
  );
  return { id, result };
}

export function foregroundJob(id: string, ownsError = false): void {
  const job = jobs.get(id);
  if (job?.background === false && job.ownsError === ownsError) return;
  patch(id, { background: false, ownsError });
}

export function backgroundJob(id: string): void {
  if (jobs.get(id)?.background === true) return;
  patch(id, { background: true });
}

export async function cancelJob(id: string): Promise<void> {
  if (jobs.get(id)?.status !== 'running') return;
  await jobApi.cancel(id);
}

export function clearSettledJobs(): void {
  let changed = false;
  for (const job of jobs.values()) {
    if (job.status === 'running') continue;
    jobs.delete(job.id);
    changed = true;
  }
  if (changed) emit();
}

export function getJobs(): Job[] {
  return snapshot;
}
