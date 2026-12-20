import { createStore, useSelector } from '@tanstack/react-store';

import type { Screenshot } from '@/api/screenshots';

interface RemoveDialogState {
  isOpen: boolean;
  target: Screenshot | null;
}

export const removeStore = createStore(
  { isOpen: false, target: null } as RemoveDialogState,
  ({ setState }) => ({
    open: (target: Screenshot) => setState(() => ({ isOpen: true, target })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useRemoveDialog() {
  const state = useSelector(removeStore, (current) => current);
  return { ...state, ...removeStore.actions };
}
