import { m } from '@/paraglide/messages.js';

import { logger } from './logger';

export interface AppError {
  code: string;
  params?: Record<string, string>;
  detail?: string;
}

const UNKNOWN = 'common.unknown';
const log = logger.child({ scope: 'query' });

type Translate = (params?: Record<string, string>) => string;
const messages = m as unknown as Record<string, Translate | undefined>;

export function isAppError(value: unknown): value is AppError {
  return (
    typeof value === 'object' &&
    value !== null &&
    typeof (value as { code?: unknown }).code === 'string'
  );
}

export function toAppError(value: unknown): AppError {
  if (isAppError(value)) return value;
  return { code: UNKNOWN, detail: String(value) };
}

export function errorMessage(error: unknown): string {
  const { code, params } = toAppError(error);
  const translate =
    messages[`app.errors.${code}`] ?? messages[`app.errors.${UNKNOWN}`];
  return translate?.(params) ?? code;
}

export function logError(error: unknown): void {
  const { code, detail } = toAppError(error);
  log.debug({ code, detail }, 'command failed');
}
