import { SidebarDialog } from '@/components/sidebar-dialog';
import { useRegistry } from '@/lib/registry';
import { m } from '@/paraglide/messages.js';

import { settingsSections } from '../registry';
import { useSettingsDialog } from '../store';

export function SettingsDialog() {
  const { isOpen, section, open, close } = useSettingsDialog();
  const sections = useRegistry(settingsSections);

  return (
    <SidebarDialog
      open={isOpen}
      onClose={close}
      title={m['app.nav.settings']()}
      description={m['app.settings.description']()}
      root={m['app.nav.settings']()}
      items={sections}
      active={section}
      onSelect={open}
    >
      {(item) => <item.content />}
    </SidebarDialog>
  );
}
