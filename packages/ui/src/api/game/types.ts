// Generated from the WIT by scripts/gen-wire.sh. Do not edit.

export interface Account {
  uuid: string;
  name: string;
  needsReauth: boolean;
}

export type ContentKind = 'mod' | 'modpack' | 'resource-pack' | 'shader' | 'data-pack' | 'plugin' | 'behavior-pack';

export type Edition = 'java' | 'bedrock';

export interface Flavor {
  id: string;
  name: string;
  summary: string;
  accepts: Array<ContentKind>;
}

export interface GameVersion {
  id: string;
  kind: VersionKind;
  stable: boolean;
}

export interface JavaRelease {
  major: number;
  lts: boolean;
}

export interface JavaRuntime {
  vendor: string;
  major: number;
  releaseName: string;
  inUse: boolean;
}

export interface Process {
  id: string;
  entry: string;
  running: boolean;
}

export type Side = 'server' | 'client';

export type VersionKind = 'release' | 'snapshot' | 'old-beta' | 'old-alpha';
