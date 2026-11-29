import type { JobInfo, JobSubject, Jobs, ProvisionPhase } from '@/api';

import { publishJob } from './bus';
import { now, str } from './support';

const TICK_MS = 260;

const running = new Map<string, { info: JobInfo; cancel: () => void }>();

export const subjectOf = (
  kind: JobSubject['kind'],
  id: string,
): JobSubject => ({ kind, id });

interface Plan<K extends keyof Jobs> {
  id: string;
  channel: K;
  subject?: JobSubject;
  ticks: Jobs[K]['progress'][];
  done: () => Jobs[K]['done'];
}

export function runPlan<K extends keyof Jobs>(plan: Plan<K>): { id: string } {
  if (running.has(plan.id)) return { id: plan.id };

  let tick = 0;
  let timer = 0;
  const settle = () => {
    window.clearInterval(timer);
    running.delete(plan.id);
  };

  const info: JobInfo = {
    id: plan.id,
    channel: plan.channel,
    subject: plan.subject,
    startedUnix: now(),
    progress: null,
  };

  timer = window.setInterval(() => {
    if (tick < plan.ticks.length) {
      info.progress = plan.ticks[tick];
      publishJob(
        plan.id,
        plan.channel,
        { state: 'progress', ...plan.ticks[tick] },
        plan.subject,
      );
      tick += 1;
      return;
    }
    settle();
    publishJob(
      plan.id,
      plan.channel,
      { state: 'done', ...plan.done() },
      plan.subject,
    );
  }, TICK_MS);

  running.set(plan.id, {
    info,
    cancel: () => {
      settle();
      publishJob(plan.id, plan.channel, { state: 'cancelled' }, plan.subject);
    },
  });
  return { id: plan.id };
}

export const listJobs = (): JobInfo[] =>
  [...running.values()].map(({ info }) => info);

interface JobStep {
  phase: ProvisionPhase;
  detail?: string;
  bytes?: number;
}

type ProvisionJob = {
  [K in keyof Jobs]: Jobs[K]['progress'] extends { phase: ProvisionPhase }
    ? K
    : never;
}[keyof Jobs];

export function startJob<K extends ProvisionJob>(plan: {
  id: string;
  channel: K;
  subject?: JobSubject;
  steps: JobStep[];
  done: () => Jobs[K]['done'];
}): { id: string } {
  const total = plan.steps.length;
  const overallTotal = plan.steps.reduce((sum, s) => sum + (s.bytes ?? 0), 0);
  let overallCurrent = 0;
  return runPlan({
    id: plan.id,
    channel: plan.channel,
    subject: plan.subject,
    ticks: plan.steps.map((step, index) => {
      overallCurrent += step.bytes ?? 0;
      return {
        phase: step.phase,
        current: step.bytes ?? index + 1,
        total: step.bytes ?? total,
        detail: step.detail ?? '',
        item: 0,
        items: 0,
        overallCurrent,
        overallTotal,
      };
    }),
    done: plan.done,
  });
}

export function cancelJob(id: string): boolean {
  const job = running.get(id);
  if (!job) return false;
  job.cancel();
  return true;
}

export function jobIdOf(
  payload: Record<string, unknown>,
  family: string,
): string {
  return str(payload, 'id', `${family}-${Date.now().toString(36)}`);
}
