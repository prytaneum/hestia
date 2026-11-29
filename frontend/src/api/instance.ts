import { call } from './core/ipc';
import { type JobRun, runJob } from './core/jobs';
import type {
  InstanceCreateParams,
  InstanceDetails,
  InstanceInfo,
  InstanceLaunchDone,
  InstanceLaunchParams,
  InstanceServerEditParams,
  InstanceServersWriteResult,
  InstanceUpdateDone,
  InstanceUpdateParams,
  RecentPlay,
  ServerEntry,
  WorldInfo,
} from './types/instance';
import type { ServerPingResult } from './types/server';

export function list(): Promise<InstanceInfo[]> {
  return call('instance.list');
}

export function info(instance: string): Promise<InstanceDetails> {
  return call('instance.info', { instance });
}

export function create(
  params: Partial<InstanceCreateParams>,
): Promise<InstanceInfo> {
  return call('instance.create', params);
}

export function update(
  params: Omit<InstanceUpdateParams, 'id'>,
  job: JobRun,
): Promise<InstanceUpdateDone> {
  return runJob('instance.update', params, job);
}

export function worlds(instance: string): Promise<WorldInfo[]> {
  return call('instance.worlds', { instance });
}

export function recent(): Promise<RecentPlay[]> {
  return call('instance.recent');
}

export function servers(instance: string): Promise<ServerEntry[]> {
  return call('instance.servers', { instance });
}

export function serverEdit(
  params: Partial<InstanceServerEditParams>,
): Promise<InstanceServersWriteResult> {
  return call('instance.server.edit', params);
}

export function serverRemove(
  instance: string,
  server: string,
): Promise<InstanceServersWriteResult> {
  return call('instance.server.remove', { instance, server });
}

export function serversArrange(
  instance: string,
  order: string[],
): Promise<InstanceServersWriteResult> {
  return call('instance.servers.arrange', { instance, order });
}

export function pingAddress(address: string): Promise<ServerPingResult> {
  return call('minecraft.ping', { address });
}

export function launch(
  params: Partial<InstanceLaunchParams>,
  job: JobRun,
): Promise<InstanceLaunchDone> {
  return runJob('instance.launch', params, job);
}
