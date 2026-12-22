import { members } from './core/members';
import { client } from './core/transport';
import type { SkinVariant, TextureFile, Wardrobe } from './generated/desktop';

export type {
  Cape,
  Skin,
  SkinVariant,
  TextureFile,
  Wardrobe,
} from './generated/desktop';

export const SKIN_VARIANTS = members<SkinVariant>({
  classic: true,
  slim: true,
});

export interface SkinDetails {
  name: string;
  variant: SkinVariant;
}

export const skinsApi = {
  wardrobe: (account: string) =>
    client.call<Wardrobe>('skins', 'wardrobe', { account }),
  readTexture: (path: string) =>
    client.call<TextureFile>('skins', 'read_texture', { path }),
  add: (account: string, path: string, details: SkinDetails) =>
    client.call<Wardrobe>('skins', 'add_skin', {
      account,
      path,
      ...details,
    }),
  update: (account: string, key: string, details: SkinDetails) =>
    client.call<Wardrobe>('skins', 'update_skin', {
      account,
      key,
      ...details,
    }),
  equip: (account: string, key: string) =>
    client.call<Wardrobe>('skins', 'equip_skin', { account, key }),
  remove: (key: string) => client.call<void>('skins', 'remove_skin', { key }),
  setCape: (account: string, cape: string | null) =>
    client.call<Wardrobe>('skins', 'set_cape', { account, cape }),
};
