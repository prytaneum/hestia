import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import {
  type Skin,
  type SkinDetails,
  skinsApi,
  type Wardrobe,
} from '@/api/skins';
import { useActiveAccount } from '@/features/auth';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { detectVariant } from '../model/detect-variant';
import { skinName } from '../model/labels';
import type { OutfitChange } from '../model/outfit';
import { skinDialogStore } from '../store';
import { wardrobeKey, wardrobeQuery } from './options';

export function useWardrobe(account: string) {
  return useQuery(wardrobeQuery(account));
}

function useWardrobeChange<V>(
  change: (account: string, variables: V) => Promise<Wardrobe>,
  inlineError = false,
) {
  const queryClient = useQueryClient();
  const account = useActiveAccount().data?.id ?? '';
  return useMutation({
    meta: { inlineError },
    scope: { id: 'skins' },
    mutationFn: async (variables: V) => {
      const { queryKey } = wardrobeQuery(account);
      const wardrobe = await change(account, variables);
      await queryClient.cancelQueries({ queryKey });
      queryClient.setQueryData(queryKey, wardrobe);
    },
    onError: () => queryClient.invalidateQueries({ queryKey: wardrobeKey }),
  });
}

export function useEquipOutfit() {
  return useWardrobeChange(
    async (account, { skin, cape }: OutfitChange): Promise<Wardrobe> => {
      const dressed = skin && (await skinsApi.equip(account, skin));
      if (cape !== undefined) return skinsApi.setCape(account, cape);
      return dressed || skinsApi.wardrobe(account);
    },
  );
}

export function useAddSkin() {
  return useWardrobeChange(
    (account, { path, ...details }: SkinDetails & { path: string }) =>
      skinsApi.add(account, path, details),
    true,
  );
}

export function useUpdateSkin() {
  return useWardrobeChange(
    (account, { key, ...details }: SkinDetails & { key: string }) =>
      skinsApi.update(account, key, details),
    true,
  );
}

export function useRemoveSkin() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (skin: Skin) => skinsApi.remove(skin.key),
    onSuccess: (_, skin) => {
      queryClient.setQueriesData<Wardrobe>(
        { queryKey: wardrobeKey },
        (wardrobe) =>
          wardrobe && {
            ...wardrobe,
            skins: wardrobe.skins.filter((item) => item.key !== skin.key),
          },
      );
      notify({
        level: 'success',
        title: m['app.skins.notice.removed']({ name: skinName(skin) }),
      });
    },
  });
}

export function useOpenTexture() {
  return useMutation({
    mutationFn: async (path: string) => {
      const file = await skinsApi.readTexture(path);
      return { file, variant: await detectVariant(file.texture) };
    },
    onSuccess: (texture, path) =>
      skinDialogStore.actions.open({ kind: 'add', path, ...texture }),
  });
}
