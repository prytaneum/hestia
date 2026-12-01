import { invoke } from '@tauri-apps/api/core';
import pino from 'pino';

const FORWARD_FROM = 'warn';

const dev = import.meta.env.DEV;
const testing = import.meta.env.MODE === 'test';

function forward(level: string, logEvent: pino.LogEvent) {
  const [first, ...rest] = logEvent.messages;
  const message = typeof first === 'string' ? first : JSON.stringify(first);
  const fields = [...logEvent.bindings, ...rest];
  invoke('log_write', {
    level,
    message,
    fields: fields.length > 0 ? JSON.stringify(fields) : null,
  }).catch(() => {});
}

function write(entry: object) {
  const { time, level, msg, feature, ...fields } = entry as Record<
    string,
    unknown
  >;
  const scope = feature ? `[${feature}] ` : '';
  const rest = Object.keys(fields).length ? ` ${JSON.stringify(fields)}` : '';
  const line = `${scope}${msg ?? ''}${rest}`;
  const severity = Number(level);
  if (severity >= 50) console.error(line);
  else if (severity >= 40) console.warn(line);
  else if (severity >= 30) console.info(line);
  else console.debug(line);
}

export const log = pino({
  level: testing ? 'silent' : dev ? 'debug' : FORWARD_FROM,
  browser: {
    write,
    transmit: { level: FORWARD_FROM, send: forward },
  },
});

export function logger(feature: string) {
  return log.child({ feature });
}
