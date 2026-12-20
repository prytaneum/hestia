import { z } from 'zod';

import { randomIcon } from './icon';

export const createFormSchema = z
  .object({
    loader: z.string().min(1),
    gameVersion: z.string().min(1),
    loaderVersion: z.string().nullable(),
    name: z.string().trim(),
  })
  .transform(({ loader, gameVersion, loaderVersion, name }) => ({
    name: name || gameVersion,
    gameVersion,
    loader,
    loaderVersion,
    icon: randomIcon(),
  }));

export type CreateFormValues = z.input<typeof createFormSchema>;

export const createFormDefaults: CreateFormValues = {
  loader: 'vanilla',
  gameVersion: '',
  loaderVersion: null,
  name: '',
};
