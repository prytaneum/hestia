import { z } from 'zod';

import { LOADER_KINDS } from '@/api/instance';

export const createFormSchema = z
  .object({
    loader: z.enum(LOADER_KINDS),
    gameVersion: z.string().min(1),
    name: z.string().trim(),
  })
  .transform(({ loader, gameVersion, name }) => ({
    name: name || gameVersion,
    gameVersion,
    loader,
    loaderVersion: null,
  }));

export type CreateFormValues = z.input<typeof createFormSchema>;

export const createFormDefaults: CreateFormValues = {
  loader: 'vanilla',
  gameVersion: '',
  name: '',
};
