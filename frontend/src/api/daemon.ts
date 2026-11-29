import { call, invokeCommand } from './core/ipc';
import type { DaemonStatusResult } from './types/daemon';

export function status(): Promise<DaemonStatusResult> {
  return call('daemon.status');
}

export async function stop(stopProcesses = false): Promise<boolean> {
  const result = await call('daemon.stop', { stopProcesses });
  return result.stopping;
}

export async function start(): Promise<DaemonStatusResult> {
  await invokeCommand('start_daemon');
  return status();
}

export async function restart(): Promise<DaemonStatusResult> {
  await stop(false);
  return relaunch();
}

export async function relaunch(): Promise<DaemonStatusResult> {
  await invokeCommand('relaunch_daemon');
  return status();
}
