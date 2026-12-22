import { useContentEvents } from '@/features/content';
import { useDaemonEvents } from '@/features/daemon';
import { useInstanceEvents } from '@/features/instances';
import { useJavaEvents } from '@/features/java';
import { useMultiplayerEvents } from '@/features/multiplayer';
import { useScreenshotEvents } from '@/features/screenshots';
import { useServerEvents } from '@/features/servers';
import { useStorageEvents } from '@/features/storage';

import { liveSyncs } from '../live-sync';

export function registerLiveSync() {
  liveSyncs.register(
    { id: 'instances', useEvents: useInstanceEvents },
    { id: 'daemon', useEvents: useDaemonEvents },
    { id: 'servers', useEvents: useServerEvents },
    { id: 'content', useEvents: useContentEvents },
    { id: 'multiplayer', useEvents: useMultiplayerEvents },
    { id: 'screenshots', useEvents: useScreenshotEvents },
    { id: 'java', useEvents: useJavaEvents },
    { id: 'storage', useEvents: useStorageEvents },
  );
}
