import { useInstanceEvents } from '@/features/instances';
import { useJavaEvents } from '@/features/java';
import { useStorageEvents } from '@/features/storage';

export function LiveSync() {
  useInstanceEvents();
  useJavaEvents();
  useStorageEvents();
  return null;
}
