import type { ConsoleLevel, FromWorker } from './protocol';

export const LINES_PER_SECOND = 20;
export const LINE_BYTES = 2048;

const LEVELS = {
  debug: 'debug',
  log: 'info',
  info: 'info',
  warn: 'warn',
  error: 'error',
} as const satisfies Record<string, ConsoleLevel>;

type Method = keyof typeof LEVELS;
export type ConsoleTarget = Record<Method, (...args: unknown[]) => void>;

const encoder = new TextEncoder();
const decoder = new TextDecoder();

function show(value: unknown): string {
  if (typeof value === 'string') return value;
  try {
    return JSON.stringify(value) ?? String(value);
  } catch {
    return String(value);
  }
}

export function clip(text: string): string {
  const bytes = encoder.encode(text);
  return bytes.length <= LINE_BYTES
    ? text
    : decoder.decode(bytes.subarray(0, LINE_BYTES)).replace(/�$/, '');
}

/**
 * Sends what the module logs to the host as it is logged, at most 20 lines a second and 2 KiB a line;
 * the excess is dropped and counted in one line when its second ends. The original methods still run.
 */
export function forwardConsole(
  target: ConsoleTarget,
  post: (message: FromWorker) => void,
  now: () => number = Date.now,
): () => void {
  let since = now();
  let lines = 0;
  let dropped = 0;
  let flush: ReturnType<typeof setTimeout> | undefined;
  const original = { ...target };
  const report = () => {
    clearTimeout(flush);
    if (dropped === 0) return false;
    post({
      type: 'console',
      level: 'warn',
      text: `${dropped} console lines dropped`,
    });
    dropped = 0;
    return true;
  };
  for (const method of Object.keys(LEVELS) as Method[]) {
    target[method] = (...args: unknown[]) => {
      original[method].apply(target, args);
      const at = now();
      if (at - since >= 1000) {
        since = at;
        lines = report() ? 1 : 0;
      }
      if (lines >= LINES_PER_SECOND) {
        if (dropped++ === 0) flush = setTimeout(report, since + 1000 - at);
        return;
      }
      lines++;
      post({
        type: 'console',
        level: LEVELS[method],
        text: clip(args.map(show).join(' ')),
      });
    };
  }
  return () => {
    clearTimeout(flush);
    Object.assign(target, original);
  };
}
