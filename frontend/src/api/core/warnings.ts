import { m } from '@/paraglide/messages.js';
import type { WarningInfo } from '../types/warning';

const msg = m as unknown as Record<
  string,
  (params?: Record<string, unknown>) => string
>;

const TOKEN_FIELDS = new Set(['unit']);

function token(value: unknown): string {
  return typeof value === 'string'
    ? (msg[`warning.token.${value}`]?.() ?? value)
    : String(value);
}

function params(info: WarningInfo): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(info)) {
    if (key === 'kind') continue;
    out[key] = TOKEN_FIELDS.has(key) ? token(value) : value;
  }
  return out;
}

export function warningMessage(info: WarningInfo): string {
  return msg[`warning.kind.${info.kind}`]?.(params(info)) ?? '';
}

export function warningHint(info: WarningInfo): string {
  return msg[`warning.hint.${info.kind}`]?.(params(info)) ?? '';
}
