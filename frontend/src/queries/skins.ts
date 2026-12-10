import { queryOptions, useQuery } from '@tanstack/react-query';
import type { Skin, SkinListResult, SkinVariant } from '../api';
import * as api from '../api/skins';
import { queryClient } from './core/client';
import { keys } from './core/keys';
import { mutation, optimisticUpdate } from './core/mutation';

export const skinQueries = {
  list: (account = '') =>
    queryOptions({
      queryKey: keys.skins.list(account),
      queryFn: () => api.list(account),
    }),
};

function optimisticList(
  account: string,
  update: (list: SkinListResult) => SkinListResult,
): (() => void) | undefined {
  return optimisticUpdate(keys.skins.list(account), update);
}

function equipSkinInList(list: SkinListResult, key: string): SkinListResult {
  return {
    ...list,
    skins: list.skins
      .filter((s) => s.source !== 'external' || s.key === key)
      .map((s) => ({ ...s, equipped: s.key === key })),
  };
}

export function useEquippedSkin(
  account = '',
  { enabled = false }: { enabled?: boolean } = {},
): Skin | undefined {
  const { data } = useQuery({
    ...skinQueries.list(account),
    enabled,
    notifyOnChangeProps: ['data'],
  });
  return data?.skins.find((s) => s.equipped);
}

export const skinMutations = {
  add: () =>
    mutation<
      Skin,
      { account?: string; name?: string; variant: SkinVariant; data: string }
    >({
      mutationKey: [...keys.skins.all, 'add'],
      mutationFn: (params) => api.add(params),
      onSuccess: (skin, { account }) =>
        queryClient.setQueryData<SkinListResult>(
          keys.skins.list(account ?? ''),
          (prev) =>
            prev
              ? {
                  ...prev,
                  skins: [
                    skin,
                    ...prev.skins
                      .filter((s) => s.key !== skin.key)
                      .map((s) => ({ ...s, equipped: false })),
                  ],
                }
              : prev,
        ),
      invalidates: () => [keys.skins.all],
    }),
  update: () =>
    mutation<
      Skin,
      { account?: string; key: string; name: string; variant: SkinVariant }
    >({
      mutationKey: [...keys.skins.all, 'update'],
      mutationFn: (params) => api.update(params),
      optimistic: ({ key, name, variant, account }) =>
        optimisticList(account ?? '', (list) => ({
          ...list,
          skins: list.skins.map((s) =>
            s.key === key ? { ...s, name, variant } : s,
          ),
        })),
      onSuccess: (skin, { account }) =>
        queryClient.setQueryData<SkinListResult>(
          keys.skins.list(account ?? ''),
          (prev) =>
            prev
              ? {
                  ...prev,
                  skins: prev.skins.map((s) =>
                    s.key === skin.key ? { ...s, ...skin } : s,
                  ),
                }
              : prev,
        ),
    }),
  equip: () =>
    mutation<void, { key: string; account?: string }>({
      mutationKey: [...keys.skins.all, 'equip'],
      mutationFn: ({ key, account }) => api.equip(key, account),
      optimistic: ({ key, account }) =>
        optimisticList(account ?? '', (list) => equipSkinInList(list, key)),
      invalidates: () => [keys.skins.all],
    }),
  remove: () =>
    mutation<void, { key: string; account?: string }>({
      mutationKey: [...keys.skins.all, 'remove'],
      mutationFn: ({ key }) => api.remove(key),
      optimistic: ({ key, account }) =>
        optimisticList(account ?? '', (list) => ({
          ...list,
          skins: list.skins.filter((s) => s.key !== key),
        })),
    }),
  equipCape: () =>
    mutation<void, { cape: string; account?: string }>({
      mutationKey: [...keys.skins.all, 'cape', 'equip'],
      mutationFn: ({ cape, account }) => api.equipCape(cape, account),
      optimistic: ({ cape, account }) =>
        optimisticList(account ?? '', (list) => ({
          ...list,
          capes: list.capes.map((c) => ({ ...c, equipped: c.id === cape })),
        })),
    }),
  clearCape: () =>
    mutation<void, { account?: string } | undefined>({
      mutationKey: [...keys.skins.all, 'cape', 'clear'],
      mutationFn: (params) => api.clearCape(params?.account),
      optimistic: (params) =>
        optimisticList(params?.account ?? '', (list) => ({
          ...list,
          capes: list.capes.map((c) => ({ ...c, equipped: false })),
        })),
    }),
};
