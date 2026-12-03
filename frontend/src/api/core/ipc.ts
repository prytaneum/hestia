import { invoke } from '@tauri-apps/api/core';
import { logger } from '@/lib/log';
import { type Channels, TIMEOUTS } from '../types/channels';
import type { ErrorInfo } from '../types/error';
import type { Empty } from '../types/generated/Empty';

const log = logger('ipc');

export const NOT_FOUND = 'not_found';
export const BAD_REQUEST = 'bad_request';
export const HANDLER_ERROR = 'handler_error';
export const UNKNOWN_CHANNEL = 'unknown_channel';
export const UNAUTHORIZED = 'unauthorized';
export const OFFLINE = 'offline';
export const TIMEOUT = 'timeout';
export const CONNECTION_LOST = 'connection_lost';
export const TRANSPORT = 'transport';

export class HestiaError extends Error {
  readonly code: string;
  readonly info: ErrorInfo | null;

  constructor(code: string, message: string, info: ErrorInfo | null = null) {
    super(message);
    this.name = 'HestiaError';
    this.code = code;
    this.info = info;
  }
}

export function isNotFound(error: unknown): boolean {
  return error instanceof HestiaError && error.code === NOT_FOUND;
}

export type ParamsArg<K extends keyof Channels> =
  Empty extends Channels[K]['params']
    ? [params?: Channels[K]['params']]
    : [params: Channels[K]['params']];

function toHestiaError(raw: unknown): HestiaError {
  if (raw && typeof raw === 'object' && 'code' in raw && 'message' in raw) {
    const { code, message, info } = raw as {
      code: string;
      message: string;
      info?: ErrorInfo | null;
    };
    return new HestiaError(code, message, info ?? null);
  }
  return new HestiaError(TRANSPORT, String(raw));
}

export function call<K extends keyof Channels>(
  channel: K,
  ...args: ParamsArg<K>
): Promise<Channels[K]['result']> {
  return request(channel, args[0] ?? {});
}

export async function request<K extends keyof Channels>(
  channel: K,
  payload: object,
  timeoutMs: number | undefined = TIMEOUTS[channel],
): Promise<Channels[K]['result']> {
  const started = performance.now();
  try {
    const result = await invoke<Channels[K]['result']>('ipc_call', {
      channel,
      payload,
      timeoutMs,
    });
    log.debug({ channel, ms: elapsed(started) }, 'call ok');
    return result;
  } catch (raw) {
    const error = toHestiaError(raw);
    log[daemonUnreachable(error) ? 'debug' : 'warn'](
      { channel, code: error.code, ms: elapsed(started) },
      `call failed: ${error.message}`,
    );
    throw error;
  }
}

function daemonUnreachable(error: HestiaError): boolean {
  return error.code === CONNECTION_LOST || error.code === TRANSPORT;
}

function elapsed(started: number): number {
  return Math.round(performance.now() - started);
}

export async function invokeCommand<T>(
  command: string,
  args: Record<string, unknown> = {},
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (raw) {
    const error = toHestiaError(raw);
    log.warn({ command, code: error.code }, `command failed: ${error.message}`);
    throw error;
  }
}

export async function tryCall<K extends keyof Channels>(
  channel: K,
  ...args: ParamsArg<K>
): Promise<Channels[K]['result'] | null> {
  try {
    return await call(channel, ...args);
  } catch (error) {
    if (isNotFound(error)) return null;
    throw error;
  }
}
