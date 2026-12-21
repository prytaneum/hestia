import { createStore, useSelector } from '@tanstack/react-store';

import type { SavedServer } from '@/api/multiplayer';

interface ServerDialogState {
  isOpen: boolean;
  target: SavedServer | null;
}

const createServerDialogStore = () =>
  createStore(
    { isOpen: false, target: null } as ServerDialogState,
    ({ setState }) => ({
      open: (target: SavedServer | null) =>
        setState(() => ({ isOpen: true, target })),
      close: () => setState((state) => ({ ...state, isOpen: false })),
    }),
  );

export const editStore = createServerDialogStore();

export const removeStore = createServerDialogStore();

export function useEditDialog() {
  const state = useSelector(editStore, (current) => current);
  return { ...state, ...editStore.actions };
}

export function useRemoveDialog() {
  const state = useSelector(removeStore, (current) => current);
  return { ...state, ...removeStore.actions };
}
