import { useContentEvents } from '@/features/content';
import { useInstanceEvents } from '@/features/instances';
import { useJavaEvents } from '@/features/java';
import { useStorageEvents } from '@/features/storage';

import { liveSyncs } from '../live-sync';

export function registerLiveSync() {
  liveSyncs.register(
    { id: 'instances', useEvents: useInstanceEvents },
    { id: 'content', useEvents: useContentEvents },
    { id: 'java', useEvents: useJavaEvents },
    { id: 'storage', useEvents: useStorageEvents },
  );
}
