import { useContentEvents } from '@/features/content';
import { useInstanceEvents } from '@/features/instances';
import { useJavaEvents } from '@/features/java';
import { useLibraryEvents } from '@/features/library';
import { useMultiplayerEvents } from '@/features/multiplayer';
import { useScreenshotEvents } from '@/features/screenshots';
import { useStorageEvents } from '@/features/storage';

import { liveSyncs } from '../live-sync';

export function registerLiveSync() {
  liveSyncs.register(
    { id: 'instances', useEvents: useInstanceEvents },
    { id: 'content', useEvents: useContentEvents },
    { id: 'multiplayer', useEvents: useMultiplayerEvents },
    { id: 'library', useEvents: useLibraryEvents },
    { id: 'screenshots', useEvents: useScreenshotEvents },
    { id: 'java', useEvents: useJavaEvents },
    { id: 'storage', useEvents: useStorageEvents },
  );
}
