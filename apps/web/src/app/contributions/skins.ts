import { LibraryMenu, skinTabs } from '@/features/skins';
import { m } from '@/paraglide/messages.js';

export function registerSkins() {
  skinTabs.register(
    {
      id: 'library',
      order: 10,
      label: m['app.skins.tabs.library'],
      menu: LibraryMenu,
    },
    { id: 'defaults', order: 20, label: m['app.skins.tabs.defaults'] },
  );
}
