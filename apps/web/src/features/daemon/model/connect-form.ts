import { z } from 'zod';

import { m } from '@/paraglide/messages.js';

const NAME = /^[A-Za-z0-9_-]{1,64}$/;

export const connectFormSchema = z.object({
  name: z
    .string()
    .trim()
    .regex(NAME, { error: () => m['errors.client.invalid_context_name']() }),
  address: z
    .string()
    .trim()
    .min(1, { error: () => m['app.daemon.connect.address_required']() }),
  token: z
    .string()
    .trim()
    .min(1, { error: () => m['app.daemon.connect.token_required']() }),
});

export type ConnectFormValues = z.input<typeof connectFormSchema>;

export const connectFormDefaults: ConnectFormValues = {
  name: '',
  address: '',
  token: '',
};
