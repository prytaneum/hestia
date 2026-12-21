import { client } from './client';

export const artworkApi = {
  hero: (game?: string) =>
    client.call<string | null>('plugin:artwork|hero', { game: game ?? null }),
};
