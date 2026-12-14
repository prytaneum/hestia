import { GearSixIcon } from '@phosphor-icons/react';

import {
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from '@/components/ui/sidebar';
import { useSettingsDialog } from '@/features/settings';
import { m } from '@/paraglide/messages.js';

export function NavSettings() {
  const { open } = useSettingsDialog();

  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <SidebarMenuButton
          tooltip={m['app.nav.settings']()}
          onClick={() => open()}
        >
          <GearSixIcon />
          <span>{m['app.nav.settings']()}</span>
        </SidebarMenuButton>
      </SidebarMenuItem>
    </SidebarMenu>
  );
}
