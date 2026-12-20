import { PlusIcon } from '@phosphor-icons/react';

import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import { WardrobePanel } from './wardrobe-panel';

export function WardrobeCreate({ onAdd }: { onAdd: () => void }) {
  return (
    <WardrobePanel
      title={m['app.skins.create.title']()}
      detail={m['app.skins.create.hint']()}
    >
      <Button variant="ember" onClick={onAdd}>
        <PlusIcon data-icon="inline-start" weight="bold" />
        {m['app.skins.create.choose']()}
      </Button>
    </WardrobePanel>
  );
}
