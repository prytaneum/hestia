import type { Channels } from '@/api';
import type { ErrorInfo } from '@/api/types';
import type { Empty } from '@/api/types/generated/Empty';

export type Handler = (payload: Record<string, unknown>) => unknown;

export type Handlers = Record<string, Handler>;

export type ChannelHandlers = {
  [K in keyof Channels]?: (
    payload: Partial<Channels[K]['params']>,
  ) => Channels[K]['result'];
};

export function twinned(server: ChannelHandlers): ChannelHandlers {
  const both: Record<string, unknown> = { ...server };
  for (const [channel, handler] of Object.entries(server)) {
    both[channel.replace(/^server\./, 'instance.')] = handler;
  }
  return both as ChannelHandlers;
}

export const now = (): number => Math.floor(Date.now() / 1000);

export const ago = (seconds: number): number => now() - seconds;

export const ok = (): Empty => ({});

export function str<P extends object>(
  payload: P,
  key: keyof P & string,
  fallback = '',
): string {
  const value: unknown = payload[key];
  return typeof value === 'string' && value !== '' ? value : fallback;
}

export function num<P extends object>(
  payload: P,
  key: keyof P & string,
  fallback = 0,
): number {
  const value: unknown = payload[key];
  return typeof value === 'number' ? value : fallback;
}

export function bool<P extends object>(
  payload: P,
  key: keyof P & string,
  fallback = false,
): boolean {
  const value: unknown = payload[key];
  return typeof value === 'boolean' ? value : fallback;
}

export function strings<P extends object>(
  payload: P,
  key: keyof P & string,
): string[] {
  const value: unknown = payload[key];
  return Array.isArray(value) ? value.map(String) : [];
}

export function fail(code: string, message: string, info?: ErrorInfo): never {
  throw { code, message, info };
}

export function slug(name: string): string {
  return (
    name
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-|-$/g, '') || 'entry'
  );
}
