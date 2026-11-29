import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

import { m } from '@/paraglide/messages.js';

interface Boot {
  daemon: 'connecting' | 'starting' | 'done';
  interface: boolean;
  library: boolean;
}

const BOOT_EVENT = 'hestia:boot';

const status = document.getElementById('status');
const bar = document.getElementById('progress');

function label(boot: Boot): string {
  if (boot.daemon === 'starting') return m['app.splash.daemon_starting']();
  if (boot.daemon === 'connecting') return m['app.splash.daemon_connecting']();
  if (!boot.interface) return m['app.splash.interface']();
  return m['app.splash.library']();
}

const DAEMON_RANK: Record<Boot['daemon'], number> = {
  connecting: 0,
  starting: 1,
  done: 2,
};

/**
 * Boot only moves forward, but the pulled state and a pushed event can arrive
 * in either order; the further one wins.
 */
let reached = -1;

function render(boot: Boot): void {
  const rank =
    DAEMON_RANK[boot.daemon] + Number(boot.interface) + Number(boot.library);
  if (rank < reached) return;
  reached = rank;
  const finished = [boot.daemon === 'done', boot.interface, boot.library];
  const done = finished.filter(Boolean).length;
  if (status) status.textContent = label(boot);
  if (bar) bar.style.transform = `scaleX(${done / finished.length})`;
}

listen<Boot>(BOOT_EVENT, (event) => render(event.payload))
  .then(() => invoke<Boot>('splash_state'))
  .then(render)
  .catch(() => {});
