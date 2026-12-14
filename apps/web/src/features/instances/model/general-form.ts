import { z } from 'zod';

import type { Instance } from '@/api/instance';
import { m } from '@/paraglide/messages.js';

export const generalFormSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, { error: () => m['app.instances.settings.name_required']() }),
});

export type GeneralFormValues = z.input<typeof generalFormSchema>;

export function generalFormValues(instance: Instance): GeneralFormValues {
  return { name: instance.name };
}
