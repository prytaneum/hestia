import { useMutation } from '@tanstack/react-query';

import { instanceApi } from '@/api/instance';

import { type IconCrop, openCrop, renderCrop } from '../model/icon-crop';

export function useOpenIconImage() {
  return useMutation({
    mutationFn: async (path: string) =>
      openCrop(await instanceApi.readIcon(path)),
  });
}

export function useRenderIcon() {
  return useMutation({ mutationFn: (crop: IconCrop) => renderCrop(crop) });
}
