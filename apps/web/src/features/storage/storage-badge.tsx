import { SidebarMenuBadge } from '@/components/ui/sidebar';
import { m } from '@/paraglide/messages.js';

import { useStorageInfo } from './queries';

export function StorageBadge() {
  const scheduled = useStorageInfo().data?.scheduled;
  if (!scheduled) return null;

  return (
    <SidebarMenuBadge>{m['app.settings.storage.badge']()}</SidebarMenuBadge>
  );
}
