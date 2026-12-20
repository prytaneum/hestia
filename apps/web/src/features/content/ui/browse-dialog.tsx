import { SquaresFourIcon } from '@phosphor-icons/react';
import { useEffect, useState } from 'react';

import type { ContentKind, InstallRequest, Project } from '@/api/content';
import type { Instance } from '@/api/instance';
import {
  SidebarDialog,
  type SidebarDialogItem,
} from '@/components/sidebar-dialog';
import { m } from '@/paraglide/messages.js';

import { kindIcon, kindLabel } from '../model/kinds';
import { BrowseView } from './browse-view';

export const BROWSE_ALL = 'all';

export type BrowseSection = ContentKind | typeof BROWSE_ALL;

export function BrowseDialog({
  kinds,
  section,
  onSectionChange,
  onClose,
  instance,
  world,
  onInstallPack,
  installingPack,
}: {
  kinds: readonly ContentKind[];
  section: BrowseSection | null;
  onSectionChange: (section: BrowseSection) => void;
  onClose: () => void;
  instance: Instance | null;
  world?: string;
  onInstallPack?: (project: Project) => void;
  installingPack?: InstallRequest;
}) {
  const open = section !== null;
  const [since, setSince] = useState(() => Date.now());
  useEffect(() => {
    if (open) setSince(Date.now());
  }, [open]);

  const items: SidebarDialogItem<BrowseSection>[] = kinds.map((id) => ({
    id,
    label: kindLabel[id],
    icon: kindIcon[id],
  }));
  if (kinds.length > 1) {
    items.unshift({
      id: BROWSE_ALL,
      label: m['app.content.all'],
      icon: SquaresFourIcon,
    });
  }

  return (
    <SidebarDialog
      open={open}
      onClose={onClose}
      title={m['app.content.browse_title']()}
      description={m['app.content.browse_description']()}
      root={world ?? instance?.name ?? m['app.content.browse_title']()}
      items={items}
      active={section ?? items[0].id}
      onSelect={onSectionChange}
      scroll={false}
    >
      {(item) => (
        <BrowseView
          key={item.id}
          kinds={item.id === BROWSE_ALL ? kinds : [item.id]}
          instance={instance}
          world={world}
          since={since}
          onInstallPack={onInstallPack}
          installingPack={installingPack}
        />
      )}
    </SidebarDialog>
  );
}
