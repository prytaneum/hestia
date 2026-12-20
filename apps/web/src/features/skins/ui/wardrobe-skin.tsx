import type { ReactNode } from 'react';

import type { Skin } from '@/api/skins';
import { useRegistry } from '@/lib/registry';

import { skinName, variantLabel } from '../model/labels';
import { variantsOf } from '../model/lineup';
import { skinTabs } from '../registry';
import { VariantToggle } from './variant-toggle';
import { WardrobePanel } from './wardrobe-panel';

export function WardrobeSkin({
  skins,
  skin,
  onSelect,
  children,
}: {
  skins: Skin[];
  skin: Skin;
  onSelect: (skin: Skin) => void;
  children: ReactNode;
}) {
  const variants = variantsOf(skins, skin);
  const tabs = useRegistry(skinTabs);
  const Menu = tabs.find((tab) => tab.id === skin.source)?.menu;

  return (
    <WardrobePanel
      title={skinName(skin)}
      menu={Menu && <Menu skin={skin} />}
      detail={
        variants.length > 1 ? (
          <VariantToggle
            value={skin.variant}
            onChange={(variant) => {
              const next = variants.find((item) => item.variant === variant);
              if (next) onSelect(next);
            }}
          />
        ) : (
          variantLabel[skin.variant]()
        )
      }
    >
      {children}
    </WardrobePanel>
  );
}
