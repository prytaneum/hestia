import { CheckIcon } from '@phosphor-icons/react';

import type { Wardrobe } from '@/api/skins';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import { type Outfit, outfitChange, wornOutfit } from '../model/outfit';
import { useEquipOutfit } from '../queries/wardrobe';

export function WardrobeEquip({
  wardrobe,
  outfit,
  onReset,
}: {
  wardrobe: Wardrobe;
  outfit: Outfit;
  onReset: () => void;
}) {
  const equip = useEquipOutfit();
  const change = outfitChange(wornOutfit(wardrobe), outfit);

  return (
    <>
      {change && (
        <Button variant="ghost" disabled={equip.isPending} onClick={onReset}>
          {m['app.skins.reset']()}
        </Button>
      )}
      <Button
        variant={change ? 'ember' : 'ghost'}
        className="min-w-28"
        disabled={!change || equip.isPending}
        onClick={() => change && equip.mutate(change)}
      >
        {!change && <CheckIcon data-icon="inline-start" />}
        {equip.isPending
          ? m['app.skins.equipping']()
          : change
            ? m['app.skins.equip']()
            : m['app.skins.equipped']()}
      </Button>
    </>
  );
}
