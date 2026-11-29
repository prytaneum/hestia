import { channels as instanceChannels } from './channels/instance';
import { installInternals } from './internals';
import { listInstances } from './state/entries';

declare global {
  interface Window {
    __hestiaMock?: { foreignLaunch: () => void };
  }
}

export async function installBrowserMock(): Promise<void> {
  installInternals();
  window.__hestiaMock = {
    foreignLaunch: () => {
      const [instance] = listInstances();
      instanceChannels['instance.launch']?.({ instance: instance.id });
    },
  };
  console.info('[mock] running against the fixture daemon (browser dev mode)');
}
