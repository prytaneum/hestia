import type { NetworkStatus } from '@/api/types';

import type { ChannelHandlers } from '../support';

const startedAt = Math.floor(Date.now() / 1000);

const OFFLINE = false;

export const channels: ChannelHandlers = {
  'net.status': (): NetworkStatus => ({
    state: OFFLINE ? 'offline' : 'online',
    offlineMode: false,
    sinceUnix: startedAt,
    lastOnlineUnix: OFFLINE ? startedAt - 900 : Math.floor(Date.now() / 1000),
  }),
};
