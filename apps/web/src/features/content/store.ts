import { createStore, useSelector } from '@tanstack/react-store';

import type { ProviderInfo, World } from '@/api/content';
import type { Remote } from '@/api/daemon';
import { createTargetDialog, useTargetDialog } from '@/lib/target-dialog';

export const removeWorldStore = createTargetDialog<World>();

export const useRemoveWorldDialog = () => useTargetDialog(removeWorldStore);

export interface KeyTarget {
  provider: ProviderInfo;
  remote: Remote | null;
}

export const keyStore = createTargetDialog<KeyTarget>();

export const useKeyDialog = () => useTargetDialog(keyStore);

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
