import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { type IconChoice, type Instance, instanceApi } from '@/api/instance';

import { type IconCrop, openCrop, renderCrop } from '../model/icon-crop';
import { detailQuery, iconImageQuery, listQuery, packQuery } from './options';

export function useIconSource({ id, icon }: Instance) {
  const image = useQuery({
    ...iconImageQuery(id, icon?.kind === 'image' ? icon.key : ''),
    enabled: icon?.kind === 'image',
  });
  const pack = useQuery({ ...packQuery(id), enabled: icon === null });
  return icon ? image.data : pack.data?.iconUrl;
}

export function useSetIcon(id: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (icon: IconChoice | null) => instanceApi.setIcon(id, icon),
    onSuccess: (instance) => {
      queryClient.setQueryData(detailQuery(id).queryKey, instance);
      queryClient.setQueryData(listQuery.queryKey, (list) =>
        list?.map((item) => (item.id === id ? instance : item)),
      );
    },
  });
}

export function useOpenIconImage() {
  return useMutation({
    mutationFn: async (path: string) =>
      openCrop(await instanceApi.readIcon(path)),
  });
}

export function useRenderIcon() {
  return useMutation({ mutationFn: (crop: IconCrop) => renderCrop(crop) });
}
