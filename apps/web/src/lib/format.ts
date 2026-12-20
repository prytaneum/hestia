import { m } from '@/paraglide/messages.js';
import { getLocale } from '@/paraglide/runtime.js';

const UNITS = ['byte', 'kilobyte', 'megabyte', 'gigabyte', 'terabyte'] as const;

export function formatBytes(bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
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

const RELATIVE_UNITS: [Intl.RelativeTimeFormatUnit, number][] = [
  ['year', 365 * 24 * 60 * 60],
  ['month', 30 * 24 * 60 * 60],
  ['week', 7 * 24 * 60 * 60],
  ['day', 24 * 60 * 60],
  ['hour', 60 * 60],
  ['minute', 60],
  ['second', 1],
];

export function formatRelative(date: string | Date): string {
  const seconds = (new Date(date).getTime() - Date.now()) / 1000;
  const format = new Intl.RelativeTimeFormat(getLocale(), { numeric: 'auto' });
  for (const [unit, size] of RELATIVE_UNITS) {
    if (Math.abs(seconds) >= size || unit === 'second') {
      return format.format(Math.round(seconds / size), unit);
    }
  }
  return format.format(0, 'second');
}

export function formatDate(date: string | Date): string {
  return new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium' }).format(
    new Date(date),
  );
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

export function formatMinutes(minutes: number): string {
  return new Intl.NumberFormat(getLocale(), {
    style: 'unit',
    unit: 'minute',
    unitDisplay: 'long',
  }).format(minutes);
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
