import { type Contribution, createRegistry, useRegistry } from '@/lib/registry';

export interface LiveSyncEntry extends Contribution {
  useEvents: () => void;
}

export const liveSyncs = createRegistry<LiveSyncEntry>();

export function LiveSync() {
  const entries = useRegistry(liveSyncs);
  return entries.map((entry) => (
    <Listener key={entry.id} useEvents={entry.useEvents} />
  ));
}

function Listener({ useEvents }: { useEvents: () => void }) {
  useEvents();
  return null;
}
