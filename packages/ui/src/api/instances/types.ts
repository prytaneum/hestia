// Generated from the WIT by scripts/gen-wire.sh. Do not edit.

export interface Instance {
  id: string;
  name: string;
  flavor: string;
  gameVersion: string;
  loaderVersion: string | null;
  javaMajor: number;
  lastPlayedUnix: bigint | null;
  playtimeSeconds: bigint;
}

export interface Screenshot {
  file: string;
  takenUnix: bigint;
  bytes: bigint;
}

export interface ServerEntry {
  name: string;
  address: string;
  acceptTextures: boolean;
}

export interface Session {
  processId: string;
  pid: number;
}

export interface WorldInfo {
  folder: string;
  name: string;
  version: string;
  lastPlayedUnix: bigint | null;
  sizeBytes: bigint;
}
