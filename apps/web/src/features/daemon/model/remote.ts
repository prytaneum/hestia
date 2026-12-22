import type { Remote } from '@/api/daemon';
import { m } from '@/paraglide/messages.js';

const SCHEME = /^[a-z]+:\/\//;
const PORT = /:\d+$/;
const LOCAL_HOST = 'localhost';

export function remoteLabel(remote: Pick<Remote, 'local' | 'name'>): string {
  return remote.local ? m['app.daemon.remote.local']() : remote.name;
}

export function remoteAddress(remote: Remote): string {
  return remote.endpoint.replace(SCHEME, '');
}

export function remoteHost(remote: Remote): string {
  return remote.local ? LOCAL_HOST : remoteAddress(remote).replace(PORT, '');
}

export function linkLabel(remote: Remote): string {
  switch (remote.state) {
    case 'connected':
      return m['app.daemon.remote.connected']({
        version: remote.version.version,
      });
    case 'connecting':
      return m['app.daemon.remote.connecting']();
    case 'unreachable':
      return m['app.daemon.remote.unreachable']();
  }
}

export function linkTone(remote: Remote): 'on' | 'warn' | 'off' {
  switch (remote.state) {
    case 'connected':
      return 'on';
    case 'connecting':
      return 'off';
    case 'unreachable':
      return 'warn';
  }
}
