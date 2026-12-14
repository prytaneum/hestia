import { z } from 'zod';

import type { Instance } from '@/api/instance';
import { m } from '@/paraglide/messages.js';

import { formatResolution, parseResolution } from './resolution';

function parsePositive(value: string): number | null | undefined {
  if (!value) return null;
  const parsed = Number(value);
  return Number.isInteger(parsed) && parsed > 0 ? parsed : undefined;
}

function parseArgs(value: string): string[] | null {
  const args = value.split(/\s+/).filter(Boolean);
  return args.length > 0 ? args : null;
}

export const javaFormSchema = z.object({
  javaRuntime: z.string().nullable(),
  memoryMax: z
    .string()
    .trim()
    .refine((value) => parsePositive(value) !== undefined, {
      error: () => m['app.instances.settings.memory_invalid'](),
    })
    .transform((value) => parsePositive(value) ?? null),
  jvmArgs: z.string().transform(parseArgs),
  resolution: z
    .string()
    .trim()
    .refine((value) => parseResolution(value) !== undefined, {
      error: () => m['app.instances.settings.resolution_invalid'](),
    })
    .transform((value) => parseResolution(value) ?? null),
});

export type JavaFormValues = z.input<typeof javaFormSchema>;

export function javaFormValues(instance: Instance): JavaFormValues {
  return {
    javaRuntime: instance.javaRuntime,
    memoryMax: instance.memoryMax ? String(instance.memoryMax) : '',
    jvmArgs: instance.jvmArgs?.join(' ') ?? '',
    resolution: formatResolution(instance.resolution),
  };
}
