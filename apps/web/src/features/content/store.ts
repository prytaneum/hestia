import { createStore, useSelector } from '@tanstack/react-store';

import type { World } from '@/api/content';

interface RemoveWorldState {
  isOpen: boolean;
  target: World | null;
}

export const removeWorldStore = createStore(
  { isOpen: false, target: null } as RemoveWorldState,
  ({ setState }) => ({
    open: (target: World) => setState(() => ({ isOpen: true, target })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useRemoveWorldDialog() {
  const state = useSelector(removeWorldStore, (current) => current);
  return { ...state, ...removeWorldStore.actions };
}
