import { z } from 'zod';

import type { Ports } from '@/api/server';
import { m } from '@/paraglide/messages.js';

const MAX_PORT = 65_535;

const portLabels: Record<string, (() => string) | undefined> = {
  game: m['app.servers.port.game'],
  rcon: m['app.servers.port.rcon'],
  management: m['app.servers.port.management'],
};

const portHints: Record<string, (() => string) | undefined> = {
  game: m['app.servers.port.game_hint'],
  rcon: m['app.servers.port.rcon_hint'],
  management: m['app.servers.port.management_hint'],
};

export function portLabel(name: string): string {
  return portLabels[name]?.() ?? name;
}

export function portHint(name: string): string | undefined {
  return portHints[name]?.();
}

export function parsePort(value: string): number | undefined {
  const port = Number(value);
  return /^\d+$/.test(value) && port > 0 && port <= MAX_PORT ? port : undefined;
}

const portSchema = z
  .string()
  .trim()
  .refine((value) => parsePort(value) !== undefined, {
    error: () => m['app.servers.port.invalid'](),
  })
  .transform(Number);

export const networkFormSchema = z.object({
  ports: z.record(z.string(), portSchema),
});

export type NetworkFormValues = z.input<typeof networkFormSchema>;

export function networkFormValues(ports: Ports): NetworkFormValues {
  return {
    ports: Object.fromEntries(
      Object.entries(ports).map(([name, port]) => [name, String(port)]),
    ),
  };
}

export function changedPorts(current: Ports, next: Ports): Ports {
  return Object.fromEntries(
    Object.entries(next).filter(([name, port]) => current[name] !== port),
  );
}
