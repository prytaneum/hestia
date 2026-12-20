import type { Skin, SkinVariant } from '@/api/skins';
import { m } from '@/paraglide/messages.js';

export const variantLabel: Record<SkinVariant, () => string> = {
  classic: m['app.skins.variant.classic'],
  slim: m['app.skins.variant.slim'],
};

export function skinName(skin: Skin): string {
  return skin.name || m['app.skins.unnamed']();
}
