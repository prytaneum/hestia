import { logger } from './logger';

const log = logger.child({ scope: 'global' });

export function installGlobalErrorLogging(): void {
  window.addEventListener('error', (event) => {
    log.error(
      {
        err: event.error ?? event.message,
        file: event.filename || undefined,
        line: event.lineno || undefined,
      },
      'uncaught error',
    );
  });
  window.addEventListener('unhandledrejection', (event) => {
    log.error({ err: event.reason }, 'unhandled rejection');
  });
}
