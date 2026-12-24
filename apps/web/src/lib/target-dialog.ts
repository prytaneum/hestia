import { createStore, useSelector } from '@tanstack/react-store';

interface TargetDialogState<T> {
  isOpen: boolean;
  target: T | null;
}

export function createTargetDialog<T>() {
  return createStore(
    { isOpen: false, target: null } as TargetDialogState<T>,
    ({ setState }) => ({
      open: (target: T) => setState(() => ({ isOpen: true, target })),
      close: () => setState((state) => ({ ...state, isOpen: false })),
    }),
  );
}

export function useTargetDialog<T>(
  store: ReturnType<typeof createTargetDialog<T>>,
) {
  const state = useSelector(store, (current) => current);
  return { ...state, ...store.actions };
}
