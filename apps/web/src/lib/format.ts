import { DateTime, Duration, type DurationLikeObject, Info } from 'luxon';

import { m } from '@/paraglide/messages.js';
import { getLocale } from '@/paraglide/runtime.js';

const UNITS = ['byte', 'kilobyte', 'megabyte', 'gigabyte', 'terabyte'] as const;

export function formatBytes(bytes: number, reference = bytes): string {
  let value = bytes;
  let scale = reference;
  let unit = 0;
  while (scale >= 1024 && unit < UNITS.length - 1) {
    scale /= 1024;
    value /= 1024;
    unit += 1;
  }
  return new Intl.NumberFormat(getLocale(), {
    style: 'unit',
    unit: UNITS[unit],
    unitDisplay: 'short',
    maximumFractionDigits: unit === 0 ? 0 : 1,
  }).format(value);
}

export function toDateTime(date: string | Date): DateTime {
  const parsed =
    date instanceof Date ? DateTime.fromJSDate(date) : DateTime.fromISO(date);
  return parsed.setLocale(getLocale());
}

export function formatRelative(date: string | Date): string {
  return toDateTime(date).toRelative() ?? '';
}

export function formatDate(date: string | Date): string {
  return toDateTime(date).toLocaleString(DateTime.DATE_MED);
}

export type ProgressUnit = 'bytes' | 'count';

export function formatProgress(
  done: number,
  total: number,
  unit: ProgressUnit = 'bytes',
): string {
  const format = unit === 'bytes' ? formatBytes : String;
  return m['app.progress']({ done: format(done), total: format(total) });
}

export function formatPercent(ratio: number): string {
  return new Intl.NumberFormat(getLocale(), {
    style: 'percent',
    maximumFractionDigits: 0,
  }).format(ratio);
}

export function formatTime(date: string | number | Date): string {
  return new Intl.DateTimeFormat(getLocale(), { timeStyle: 'medium' }).format(
    new Date(date),
  );
}

export function formatCount(count: number): string {
  return new Intl.NumberFormat(getLocale(), { notation: 'compact' }).format(
    count,
  );
}

export function formatClock(date: string | Date): string {
  return toDateTime(date).toLocaleString(DateTime.TIME_SIMPLE);
}

export function formatDay(date: string | Date): string {
  const day = toDateTime(date);
  const now = DateTime.now();
  const ahead = day.startOf('day').diff(now.startOf('day'), 'days').days;
  if (Math.abs(ahead) <= 1) {
    return day.toRelativeCalendar({ unit: 'days' }) ?? '';
  }
  if (ahead > 0 && ahead < 7) return day.weekdayLong ?? '';
  return day.toLocaleString(
    day.hasSame(now, 'year')
      ? { weekday: 'short', day: 'numeric', month: 'short' }
      : DateTime.DATE_MED_WITH_WEEKDAY,
  );
}

export function formatMoment(date: string | Date): string {
  return m['app.moment']({ day: formatDay(date), time: formatClock(date) });
}

export function formatWeekday(weekday: number): string {
  return Info.weekdays('short', { locale: getLocale() })[weekday - 1];
}

export function formatDuration(duration: DurationLikeObject): string {
  return Duration.fromObject(duration, { locale: getLocale() })
    .rescale()
    .toHuman();
}

export function formatHours(seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  const hours = Math.floor(minutes / 60);
  return new Intl.NumberFormat(getLocale(), {
    style: 'unit',
    unit: hours > 0 ? 'hour' : 'minute',
    unitDisplay: 'short',
  }).format(hours || minutes);
}

export function timeZone(): string {
  return DateTime.local().zoneName.replaceAll('_', ' ');
}

export function formatList(items: string[]): string {
  return new Intl.ListFormat(getLocale()).format(items);
}

export function capitalize(text: string): string {
  return text.charAt(0).toLocaleUpperCase(getLocale()) + text.slice(1);
}
