import type { IconChoice, LoaderKind, NewInstance } from '@/api/instance';
import { randomIcon } from '@/features/icons';

export interface CreateFormValues {
  loader: LoaderKind;
  gameVersion: string;
  loaderVersion: string | null;
  name: string;
  icon: IconChoice | null;
}

export const createFormDefaults = (): CreateFormValues => ({
  loader: 'vanilla',
  gameVersion: '',
  loaderVersion: null,
  name: '',
  icon: randomIcon(),
});

export function newInstance(
  values: CreateFormValues,
  gameVersion: string,
): NewInstance {
  return { ...values, gameVersion, name: values.name.trim() || gameVersion };
}
