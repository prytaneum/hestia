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

const SIDEBAR_KEY = 'hestia.browse-sidebar';
const COLLAPSED = 'collapsed';

function readCollapsed(): boolean {
  try {
    return localStorage.getItem(SIDEBAR_KEY) === COLLAPSED;
  } catch {
    return false;
  }
}

export const browseSidebarStore = createStore(
  { collapsed: readCollapsed() },
  ({ setState }) => ({
    setCollapsed: (collapsed: boolean) => {
      try {
        localStorage.setItem(SIDEBAR_KEY, collapsed ? COLLAPSED : 'expanded');
      } catch {}
      setState(() => ({ collapsed }));
    },
  }),
);

export function useBrowseSidebar() {
  const { collapsed } = useSelector(browseSidebarStore, (current) => current);
  return { collapsed, setCollapsed: browseSidebarStore.actions.setCollapsed };
}
