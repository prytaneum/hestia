import { useQuery } from '@tanstack/react-query';

import type { Instance } from '@/api/instance';

import { iconImageQuery, packQuery } from './options';

export function useIconSource({ id, icon }: Instance) {
  const image = useQuery({
    ...iconImageQuery(id, icon?.kind === 'image' ? icon.key : ''),
    enabled: icon?.kind === 'image',
  });
  const pack = useQuery({ ...packQuery(id), enabled: icon === null });
  return icon ? image.data : pack.data?.iconUrl;
}
