import { client } from './core/transport';

export const SKIN_VARIANTS = ['classic', 'slim'] as const;

export type SkinVariant = (typeof SKIN_VARIANTS)[number];

export interface Skin {
  key: string;
  name: string;
  variant: SkinVariant;
  texture: string;
  source: string;
  equipped: boolean;
}

export interface Cape {
  id: string;
  name: string;
  texture: string;
  equipped: boolean;
}

export interface Wardrobe {
  skins: Skin[];
  capes: Cape[];
}

export interface TextureFile {
  name: string;
  texture: string;
}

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
