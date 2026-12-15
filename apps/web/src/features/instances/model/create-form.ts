import { z } from 'zod';

import { LOADER_KINDS } from '@/api/instance';

export const createFormSchema = z
  .object({
    loader: z.enum(LOADER_KINDS),
    gameVersion: z.string().min(1),
    loaderVersion: z.string().nullable(),
    name: z.string().trim(),
  })
  .transform(({ loader, gameVersion, loaderVersion, name }) => ({
    name: name || gameVersion,
    gameVersion,
    loader,
    loaderVersion,
  }));

export type CreateFormValues = z.input<typeof createFormSchema>;

export const createFormDefaults: CreateFormValues = {
  loader: 'vanilla',
  gameVersion: '',
  loaderVersion: null,
  name: '',
};
