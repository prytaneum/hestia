// Generated from the WIT by scripts/gen-wire.sh. Do not edit.

export interface Backup {
  id: string;
  kind: BackupKind;
  createdUnix: bigint;
  size: bigint;
}

export type BackupKind = 'manual' | 'scheduled' | 'update';

export type Edition = 'java' | 'bedrock';

export interface FileEntry {
  name: string;
  path: string;
  dir: boolean;
  size: bigint;
}

export interface NewServer {
  name: string;
  edition: Edition;
  flavor: string;
  version: string;
  loaderVersion: string | null;
  port: number | null;
  eula: boolean;
}

export interface PingReply {
  playersOnline: number;
  playersMax: number;
  motd: string;
  version: string;
}

export interface Server {
  id: string;
  name: string;
  flavor: string;
  gameVersion: string;
  loaderVersion: string | null;
  edition: Edition;
  ready: boolean;
  gamePort: number;
  running: boolean;
}

export interface ServerDetails {
  id: string;
  name: string;
  flavor: string;
  gameVersion: string;
  loaderVersion: string | null;
  javaMajor: number | null;
  gamePort: number;
  diskBytes: bigint;
}

export interface Task {
  id: string;
  action: TaskAction;
  command: string;
  schedule: string;
  enabled: boolean;
  retention: number | null;
  lastRunUnix: bigint;
}

export type TaskAction = 'restart' | 'command' | 'backup';

export interface WorldInfo {
  folder: string;
  name: string;
  version: string;
  hardcore: boolean;
  sizeBytes: bigint;
}
