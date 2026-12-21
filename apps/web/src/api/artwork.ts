import { client } from './core/transport';

export const artworkApi = {
  hero: (game?: string) =>
    client.call<string | null>('artwork', 'hero', { game: game ?? null }),
};
