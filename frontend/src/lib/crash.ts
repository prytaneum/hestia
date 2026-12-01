import { isNotFound, isRedirect } from '@tanstack/react-router';
import { invoke } from '@tauri-apps/api/core';
import type { ErrorInfo } from 'react';
import type { RootOptions } from 'react-dom/client';

import { log } from './log';

// Set by TanStack Router's lazyRouteComponent before its one reload.
const ROUTER_RELOAD = 'tanstack_router_reload:';
const NOTED = 'hestia:noted:';

function detailOf(error: unknown): string {
  if (error instanceof Error) {
    return error.stack ?? `${error.name}: ${error.message}`;
  }
  try {
    return JSON.stringify(error, null, 2);
  } catch {
    return String(error);
  }
}

function messageOf(error: unknown): string {
  if (error instanceof Error) return error.message;
  return String(error);
}

export function report(kind: string, error: unknown, location = ''): void {
  log.error({ kind, location }, messageOf(error));
  invoke('crash_report', {
    kind,
    message: messageOf(error),
    location,
    detail: detailOf(error),
  }).catch(() => {});
}

function reportRender(error: unknown, info: ErrorInfo): void {
  if (isRedirect(error) || isNotFound(error)) return;
  report('ui-render', error, info.componentStack ?? '');
}

export const rootErrorHandlers: RootOptions = {
  onCaughtError: reportRender,
  onUncaughtError: reportRender,
  onRecoverableError: (error) =>
    log.warn({ kind: 'ui-recoverable' }, messageOf(error)),
};

function noteRouterReloads(): void {
  try {
    for (const key of Object.keys(sessionStorage)) {
      if (!key.startsWith(ROUTER_RELOAD) || sessionStorage.getItem(NOTED + key))
        continue;
      sessionStorage.setItem(NOTED + key, '1');
      log.warn(
        { kind: 'ui-module-reload' },
        `reloaded after a route module failed to load: ${key.slice(ROUTER_RELOAD.length)}`,
      );
    }
  } catch {}
}

export function installCrashHandlers(): void {
  noteRouterReloads();

  window.addEventListener('error', (event) => {
    const where = event.filename
      ? `${event.filename}:${event.lineno}:${event.colno}`
      : '';
    report('ui-error', event.error ?? event.message, where);
  });

  window.addEventListener('unhandledrejection', (event) => {
    report('ui-rejection', event.reason);
  });
}
