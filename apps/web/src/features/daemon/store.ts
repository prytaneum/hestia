import { createStore, useSelector } from '@tanstack/react-store';

const STORAGE_KEY = 'hestia.servers';
const ON = 'on';

function readServersOptIn(): boolean {
  try {
    return localStorage.getItem(STORAGE_KEY) === ON;
  } catch {
    return false;
  }
}

export const daemonStore = createStore(
  { serversOptIn: readServersOptIn() },
  ({ setState }) => ({
    setServersOptIn: (serversOptIn: boolean) => {
      try {
        localStorage.setItem(STORAGE_KEY, serversOptIn ? ON : 'off');
      } catch {}
      setState(() => ({ serversOptIn }));
    },
  }),
);

export function useDaemonPreferences() {
  const { serversOptIn } = useSelector(daemonStore, (current) => current);
  return { serversOptIn, setServersOptIn: daemonStore.actions.setServersOptIn };
}
