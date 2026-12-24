import { z } from 'zod';

import type { Server } from '@/api/server';
import { m } from '@/paraglide/messages.js';

const MAX_NAME = 64;

export const generalFormSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, { error: () => m['app.servers.settings.name_required']() })
    .max(MAX_NAME, { error: () => m['errors.server.invalid_name']() }),
  restartOnCrash: z.boolean(),
});

export type GeneralFormValues = z.input<typeof generalFormSchema>;

export function generalFormValues(server: Server): GeneralFormValues {
  return { name: server.name, restartOnCrash: server.restartOnCrash };
}

export const AUTOMATIC_JAVA = 'auto';

export const javaFormSchema = z.object({
  java: z
    .string()
    .transform((value) => (value === AUTOMATIC_JAVA ? null : Number(value))),
  memoryMax: z
    .string()
    .trim()
    .regex(/^[1-9]\d*$/, {
      error: () => m['app.servers.settings.memory_invalid'](),
    })
    .transform(Number),
  jvmArgs: z.string().transform((value) => value.split(/\s+/).filter(Boolean)),
});

export type JavaFormValues = z.input<typeof javaFormSchema>;

export function javaFormValues(server: Server): JavaFormValues {
  return {
    java: server.java === null ? AUTOMATIC_JAVA : String(server.java),
    memoryMax: String(server.memoryMax),
    jvmArgs: server.jvmArgs.join(' '),
  };
}
