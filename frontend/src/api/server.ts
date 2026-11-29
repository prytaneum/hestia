import { call } from './core/ipc';
import { type JobRun, runJob } from './core/jobs';
import type { BackupInfo } from './types/backup';
import type { WorldInfo } from './types/instance';
import type {
  ServerCommandCompleteResult,
  ServerCreateParams,
  ServerDetails,
  ServerDone,
  ServerInfo,
  ServerPingResult,
  ServerProperty,
  ServerStartResult,
  ServerUpdateParams,
} from './types/server';

export function list(): Promise<ServerInfo[]> {
  return call('server.list');
}

export function status(server: string): Promise<ServerInfo> {
  return call('server.status', { server });
}

export function info(server: string): Promise<ServerDetails> {
  return call('server.info', { server });
}

export function ping(server: string): Promise<ServerPingResult> {
  return call('server.ping', { server });
}

export function create(
  params: Partial<ServerCreateParams>,
  job: JobRun,
): Promise<ServerDone> {
  return runJob('server.create', params, job);
}

export function update(
  params: Partial<Omit<ServerUpdateParams, 'id'>>,
  job: JobRun,
): Promise<ServerDone> {
  return runJob('server.update', params, job);
}

export function start(server: string): Promise<ServerStartResult> {
  return call('server.start', { server });
}

export function restart(server: string): Promise<ServerStartResult> {
  return call('server.restart', { server });
}

export async function command(
  server: string,
  commandLine: string,
): Promise<string> {
  const result = await call('server.command', {
    server,
    command: commandLine,
  });
  return result.response;
}

export function complete(
  server: string,
  line: string,
): Promise<ServerCommandCompleteResult> {
  return call('server.command.complete', { server, line });
}

export function properties(server: string): Promise<ServerProperty[]> {
  return call('server.properties', { server });
}

export const backup = {
  async create(server: string, job: JobRun): Promise<BackupInfo> {
    const done = await runJob('server.backup.create', { server }, job);
    return done.backup;
  },

  list(server: string): Promise<BackupInfo[]> {
    return call('server.backup.list', { server });
  },

  async restore(
    server: string,
    backupId: string,
    job: JobRun,
  ): Promise<BackupInfo> {
    const done = await runJob(
      'server.backup.restore',
      { server, backup: backupId },
      job,
    );
    return done.backup;
  },

  async remove(server: string, backupId: string): Promise<void> {
    await call('server.backup.remove', { server, backup: backupId });
  },
};

export function worlds(server: string): Promise<WorldInfo[]> {
  return call('server.worlds', { server });
}

export function importWorld(
  server: string,
  path: string,
  use: boolean,
  job: JobRun,
): Promise<WorldInfo> {
  return runJob('server.worlds.import', { server, path, use }, job);
}
