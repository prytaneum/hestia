import type { ServerLogFile } from '@/api/server';
import type { LogSource } from '@/components/log/log-menu';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

export function logSource({
  path,
  kind,
  at,
  size,
  cause,
}: ServerLogFile): LogSource {
  const crash = kind === 'crash';
  return {
    id: path,
    at,
    crash,
    detail: crash ? (cause ?? m['app.log.crash']()) : formatBytes(size),
  };
}
