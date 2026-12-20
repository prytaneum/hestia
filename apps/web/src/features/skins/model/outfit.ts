import type { Cape, Skin, Wardrobe } from '@/api/skins';

export interface Outfit {
  skin: Skin | undefined;
  cape: Cape | undefined;
}

export interface OutfitChange {
  skin?: string;
  cape?: string | null;
}

export function wornOutfit({ skins, capes }: Wardrobe): Outfit {
  return {
    skin: skins.find((skin) => skin.equipped),
    cape: capes.find((cape) => cape.equipped),
  };
}

export function tryOn(wardrobe: Wardrobe, change: OutfitChange): Outfit {
  const worn = wornOutfit(wardrobe);
  return {
    skin:
      wardrobe.skins.find((skin) => skin.key === change.skin) ??
      worn.skin ??
      wardrobe.skins[0],
    cape:
      change.cape === undefined
        ? worn.cape
        : wardrobe.capes.find((cape) => cape.id === change.cape),
  };
}

export function outfitChange(worn: Outfit, tried: Outfit): OutfitChange | null {
  const change: OutfitChange = {};
  if (tried.skin && tried.skin.key !== worn.skin?.key) {
    change.skin = tried.skin.key;
  }
  if (tried.cape?.id !== worn.cape?.id) change.cape = tried.cape?.id ?? null;
  return Object.keys(change).length > 0 ? change : null;
}
