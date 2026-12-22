import type { NewServer, Software } from '@/api/server';

import { GAME_PORT } from './address';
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

export type CreateStep = (typeof CREATE_STEPS)[number];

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

export function isNameValid(name: string): boolean {
  return name.length > 0 && name.length <= MAX_NAME;
}

export function isPortValid(port: string): boolean {
  return port.trim() === '' || parsePort(port.trim()) !== undefined;
}

export function newServer(
  values: CreateFormValues,
  resolved: {
    software: Software | undefined;
    softwareVersion: string | null;
    gameVersion: string;
    name: string;
    memoryMax: number;
  },
): NewServer {
  const port = parsePort(values.port.trim());
  return {
    name: resolved.name,
    software: resolved.software?.id ?? values.software,
    softwareVersion: resolved.softwareVersion ?? undefined,
    gameVersion: resolved.gameVersion,
    ports: port === undefined ? undefined : { [GAME_PORT]: port },
    memoryMax: resolved.memoryMax,
    jvmArgs: [],
    eula: values.eula,
  };
}
