import { DateTime, Duration } from 'luxon';

import type { Schedule, Task, TaskAction } from '@/api/server';
import {
  formatClock,
  formatDay,
  formatDuration,
  formatList,
  formatMoment,
  formatWeekday,
} from '@/lib/format';
import { m } from '@/paraglide/messages.js';

export const WEEKDAYS = [
  'Mon',
  'Tue',
  'Wed',
  'Thu',
  'Fri',
  'Sat',
  'Sun',
] as const;

const UNITS = ['days', 'hours', 'minutes'] as const;

export type Weekday = (typeof WEEKDAYS)[number];
export type ActionKind = TaskAction['kind'];
export type Repeat = 'daily' | 'weekly' | 'interval' | 'cron';
export type IntervalUnit = (typeof UNITS)[number];

export interface TaskDraft {
  kind: ActionKind;
  command: string;
  warnMinutes: number;
  keep: number;
  repeat: Repeat;
  days: Weekday[];
  time: string;
  zone: string;
  every: number;
  unit: IntervalUnit;
  cron: string;
}

const NEW_TASK: Omit<TaskDraft, 'zone'> = {
  kind: 'backup',
  command: '',
  warnMinutes: 5,
  keep: 14,
  repeat: 'daily',
  days: ['Mon'],
  time: '04:00',
  every: 6,
  unit: 'hours',
  cron: '',
};

export const actionLabel: Record<ActionKind, () => string> = {
  backup: m['app.servers.schedule.action.backup'],
  restart: m['app.servers.schedule.action.restart'],
  stop: m['app.servers.schedule.action.stop'],
  start: m['app.servers.schedule.action.start'],
  command: m['app.servers.schedule.action.command'],
};

export function toDraft(task: Task | null): TaskDraft {
  const zone = localZone();
  if (!task) return { ...NEW_TASK, zone };
  const { action, schedule } = task;
  const draft = { ...NEW_TASK, zone, ...action };
  switch (schedule.kind) {
    case 'weekly': {
      const { days, time, zone } = schedule;
      const daily = days.length === WEEKDAYS.length;
      return {
        ...draft,
        repeat: daily ? 'daily' : 'weekly',
        days: daily ? NEW_TASK.days : days,
        time: DateTime.fromISO(time).toFormat('HH:mm'),
        zone,
      };
    }
    case 'interval':
      return { ...draft, repeat: 'interval', ...interval(schedule.minutes) };
    case 'cron':
      return {
        ...draft,
        repeat: 'cron',
        cron: schedule.expression,
        zone: schedule.zone,
      };
  }
}

export function toAction(draft: TaskDraft): TaskAction {
  const { kind, keep, warnMinutes, command } = draft;
  switch (kind) {
    case 'backup':
      return { kind, keep };
    case 'restart':
    case 'stop':
      return { kind, warnMinutes };
    case 'command':
      return { kind, command: command.trim() };
    case 'start':
      return { kind };
  }
}

export function toSchedule(draft: TaskDraft): Schedule | null {
  switch (draft.repeat) {
    case 'daily':
    case 'weekly': {
      const days = draft.repeat === 'daily' ? [...WEEKDAYS] : draft.days;
      if (days.length === 0 || !draft.time) return null;
      return { kind: 'weekly', days, time: draft.time, zone: draft.zone };
    }
    case 'interval':
      if (!Number.isInteger(draft.every) || draft.every < 1) return null;
      return {
        kind: 'interval',
        minutes: Duration.fromObject({ [draft.unit]: draft.every }).as(
          'minutes',
        ),
      };
    case 'cron': {
      const expression = draft.cron.trim();
      return expression ? { kind: 'cron', expression, zone: draft.zone } : null;
    }
  }
}

export function isComplete(draft: TaskDraft): boolean {
  if (draft.kind === 'command') return draft.command.trim() !== '';
  if (draft.kind === 'backup') {
    return Number.isInteger(draft.keep) && draft.keep >= 1;
  }
  return true;
}

export function describeSchedule(schedule: Schedule): string {
  switch (schedule.kind) {
    case 'weekly': {
      const { days, time, zone } = schedule;
      const text = m['app.servers.schedule.at']({
        days:
          days.length === WEEKDAYS.length
            ? m['app.servers.schedule.every_day']()
            : WEEKDAYS.filter((day) => days.includes(day))
                .map(weekdayLabel)
                .join(', '),
        time: formatClock(time),
      });
      return withZone(text, zone);
    }
    case 'interval':
      return m['app.servers.schedule.every']({
        interval: formatDuration({ minutes: schedule.minutes }),
      });
    case 'cron':
      return withZone(schedule.expression, schedule.zone);
  }
}

export function isForeign(zone: string): boolean {
  return zone !== localZone();
}

export function describeTask({ action, schedule }: Task): string {
  const parts = [describeSchedule(schedule)];
  if (action.kind === 'backup') {
    parts.push(m['app.servers.schedule.keeps']({ count: String(action.keep) }));
  }
  if ('warnMinutes' in action && action.warnMinutes > 0) {
    parts.push(
      m['app.servers.schedule.warns']({
        time: formatDuration({ minutes: action.warnMinutes }),
      }),
    );
  }
  return parts.join(' · ');
}

export function describeRuns(runs: string[]): string {
  const clocks = new Set(runs.map(formatClock));
  if (runs.length < 2 || clocks.size > 1) {
    return formatList(runs.map(formatMoment));
  }
  return m['app.moment']({
    day: formatList(runs.map(formatDay)),
    time: formatClock(runs[0]),
  });
}

export function weekdayLabel(day: Weekday): string {
  return formatWeekday(WEEKDAYS.indexOf(day) + 1);
}

export function nextTask(tasks: Task[]): Task | undefined {
  return tasks
    .filter((task) => task.enabled && task.next)
    .sort((a, b) => (a.next ?? '').localeCompare(b.next ?? ''))
    .at(0);
}

export function backupTasks(tasks: Task[]): Task[] {
  return tasks.filter((task) => task.action.kind === 'backup' && task.enabled);
}

function interval(minutes: number): { every: number; unit: IntervalUnit } {
  const duration = Duration.fromObject({ minutes });
  const unit =
    UNITS.find((name) => Number.isInteger(duration.as(name))) ?? 'minutes';
  return { every: duration.as(unit), unit };
}

function withZone(text: string, zone: string): string {
  return isForeign(zone)
    ? m['app.servers.schedule.in_zone']({ schedule: text, zone })
    : text;
}

function localZone(): string {
  return DateTime.local().zoneName;
}
