import type { NewPackServer, NewServer } from '@/api/server';

import { GAME_PORT } from './address';
import type { PackChoice } from './pack';
import { parsePort } from './ports';

export interface CreateFormValues {
  software: string;
  gameVersion: string;
  softwareVersion: string | null;
  name: string;
  remote: string;
  memoryMax: number | null;
  port: string;
  eula: boolean;
}

export const CREATE_STEPS = ['software', 'setup', 'create'] as const;

export const PACK_STEPS = ['setup', 'create'] as const;

export type CreateStep = 'files' | 'software' | 'setup' | 'create' | 'import';

export const EULA_URL = 'https://aka.ms/MinecraftEULA';

export const createFormDefaults: CreateFormValues = {
  software: '',
  gameVersion: '',
  softwareVersion: null,
  name: '',
  remote: '',
  memoryMax: null,
  port: '',
  eula: false,
};

const MAX_NAME = 64;

export function packServerName(pack: PackChoice): string {
  return pack.name.trim().slice(0, MAX_NAME);
}

export function packDefaults(pack: PackChoice): CreateFormValues {
  return {
    ...createFormDefaults,
    software: pack.software ?? '',
    gameVersion: pack.gameVersion,
    name: packServerName(pack),
  };
}

export function isNameValid(name: string): boolean {
  return name.length > 0 && name.length <= MAX_NAME;
}

export function isPortValid(port: string): boolean {
  return port.trim() === '' || parsePort(port.trim()) !== undefined;
}

export type CreateRequest =
  | { kind: 'server'; server: NewServer; packFile?: string }
  | { kind: 'pack'; server: NewPackServer };

export function createRequest(
  values: CreateFormValues,
  resolved: {
    software: string;
    softwareVersion: string | null;
    gameVersion: string;
    name: string;
    memoryMax: number;
  },
  pack: PackChoice | null,
): CreateRequest {
  const port = parsePort(values.port.trim());
  const common = {
    name: resolved.name,
    ports: port === undefined ? undefined : { [GAME_PORT]: port },
    memoryMax: resolved.memoryMax,
    eula: values.eula,
  };
  if (pack?.source.kind === 'project') {
    return { kind: 'pack', server: { ...common, pack: pack.source.request } };
  }
  return {
    kind: 'server',
    server: {
      ...common,
      software: resolved.software,
      softwareVersion: resolved.softwareVersion ?? undefined,
      gameVersion: resolved.gameVersion,
      jvmArgs: [],
    },
    packFile: pack?.source.path,
  };
}
