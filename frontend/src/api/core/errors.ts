import { m } from '@/paraglide/messages.js';
import type { ErrorInfo } from '../types/error';
import { HestiaError } from './ipc';

const msg = m as unknown as Record<
  string,
  (params?: Record<string, unknown>) => string
>;

const TOKEN_TABLES = ['domain.entry_type.', 'error.token.'];

const TOKEN_FIELDS = new Set([
  'field',
  'format',
  'reason',
  'entry',
  'scope',
  'service',
  'source',
  'operation',
  'what',
  'actual',
  'expected',
  'requested',
  'unit',
]);

function token(value: unknown): string {
  if (value == null) return token('upstream');
  if (typeof value === 'object') return parameterised(value);
  if (typeof value !== 'string') return String(value);
  for (const table of TOKEN_TABLES) {
    const hit = msg[`${table}${value}`];
    if (hit) return hit();
  }
  return value;
}

// A token that carries data arrives as `{ name: { ...params } }`.
function parameterised(value: object): string {
  const [name, fields] = Object.entries(value)[0] ?? [];
  return msg[`error.token.${name}`]?.(interpolations(fields ?? {})) ?? '';
}

function interpolations(fields: Record<string, unknown>) {
  const params: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(fields)) {
    if (key === 'kind') continue;
    if (Array.isArray(value)) params[key] = value.map(token).join(', ');
    else if (TOKEN_FIELDS.has(key)) params[key] = token(value);
    else params[key] = value;
  }
  return params;
}

export function errorMessageFromInfo(info: ErrorInfo): string {
  return msg[`error.kind.${info.kind}`]?.(interpolations(info)) ?? '';
}

export function errorHintFromInfo(info: ErrorInfo): string {
  return msg[`error.hint.${info.kind}`]?.(interpolations(info)) ?? '';
}

function codeFallback(code: string): string {
  return msg[`error.code.${code}`]?.() ?? '';
}

export function errorHint(error: unknown): string {
  return error instanceof HestiaError && error.info
    ? errorHintFromInfo(error.info)
    : '';
}

export function errorMessage(error: unknown): string {
  if (!(error instanceof HestiaError)) {
    return error instanceof Error ? error.message : String(error);
  }
  if (error.info) {
    const rendered = errorMessageFromInfo(error.info);
    if (rendered) return rendered;
  }
  return codeFallback(error.code) || error.message;
}
