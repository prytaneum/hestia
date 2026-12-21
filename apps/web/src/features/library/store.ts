import { createStore, useSelector } from '@tanstack/react-store';

const STORAGE_KEY = 'hestia.launcher-art';
const OFF = 'off';

function readLauncherArt(): boolean {
  try {
    return localStorage.getItem(STORAGE_KEY) !== OFF;
  } catch {
    return true;
  }
}

interface LibraryState {
  launcherArt: boolean;
  selected: string | null;
}

export const libraryStore = createStore(
  { launcherArt: readLauncherArt(), selected: null } as LibraryState,
  ({ setState }) => ({
    showLauncherArt: (launcherArt: boolean) => {
      try {
        localStorage.setItem(STORAGE_KEY, launcherArt ? 'on' : OFF);
      } catch {}
      setState((state) => ({ ...state, launcherArt }));
    },
    select: (selected: string) => setState((state) => ({ ...state, selected })),
  }),
);

export function useLibraryState() {
  const state = useSelector(libraryStore, (current) => current);
  return { ...state, ...libraryStore.actions };
}
