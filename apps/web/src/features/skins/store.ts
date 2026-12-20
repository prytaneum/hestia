import { createStore, useSelector } from '@tanstack/react-store';

import type { Skin, SkinVariant, TextureFile } from '@/api/skins';

export type SkinDialog =
  | { kind: 'add'; path: string; file: TextureFile; variant: SkinVariant }
  | { kind: 'edit'; skin: Skin }
  | { kind: 'remove'; skin: Skin };

interface SkinDialogState {
  isOpen: boolean;
  dialog: SkinDialog | null;
}

export const skinDialogStore = createStore(
  { isOpen: false, dialog: null } as SkinDialogState,
  ({ setState }) => ({
    open: (dialog: SkinDialog) => setState(() => ({ isOpen: true, dialog })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useSkinDialog() {
  const state = useSelector(skinDialogStore, (current) => current);
  return { ...state, ...skinDialogStore.actions };
}
