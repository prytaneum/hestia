import type { Cape, Skin } from '@/api/skins';
import { m } from '@/paraglide/messages.js';

import type { Figure } from './figure';
import { skinName } from './labels';

export const LIBRARY = 'library';
export const CAPES = 'capes';
export const NEW_SKIN = 'new';
export const NO_CAPE = 'none';

export interface LineupItem extends Figure {
  label: string;
  equipped: boolean;
}

export function figureId(skin: Skin): string {
  return skin.source === 'defaults' ? skin.name : skin.key;
}

export function variantsOf(skins: Skin[], skin: Skin): Skin[] {
  return skins.filter(
    (item) => item.source === skin.source && figureId(item) === figureId(skin),
  );
}

export function lineup(skins: Skin[], selected: Skin): Skin[] {
  const figures = new Map<string, Skin>();
  for (const skin of skins) {
    const id = figureId(skin);
    if (!figures.has(id) || skin.equipped) figures.set(id, skin);
  }
  figures.set(figureId(selected), selected);
  return [...figures.values()];
}

export function skinItems(
  skins: Skin[],
  selected: Skin,
  cape: Cape | undefined,
): LineupItem[] {
  return skins.map((skin) => ({
    id: figureId(skin),
    label: skinName(skin),
    equipped: skin.equipped,
    variant: skin.variant,
    texture: skin.texture,
    cape: skin === selected ? cape?.texture : undefined,
  }));
}

export function newSkinItem(texture: string): LineupItem {
  return {
    id: NEW_SKIN,
    label: m['app.skins.create.title'](),
    equipped: false,
    variant: 'classic',
    texture,
  };
}

export function capeItems(capes: Cape[], skin: Skin): LineupItem[] {
  const look = {
    variant: skin.variant,
    texture: skin.texture,
    facing: 'back',
  } as const;
  return [
    {
      ...look,
      id: NO_CAPE,
      label: m['app.skins.no_cape'](),
      equipped: !capes.some((cape) => cape.equipped),
    },
    ...capes.map((cape) => ({
      ...look,
      id: cape.id,
      label: cape.name,
      equipped: cape.equipped,
      cape: cape.texture,
    })),
  ];
}
