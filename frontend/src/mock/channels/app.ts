import type { DaemonStatusResult } from '@/api/types';

import { connection } from '../bus';
import { HOME } from '../state/entries';
import type { ChannelHandlers } from '../support';

const PID = 4_242;
const started = Date.now();

export const status = (): DaemonStatusResult => ({
  pid: PID,
  version: '0.0.1',
  uptimeSeconds: Math.floor((Date.now() - started) / 1000),
  home: HOME,
  log: `${HOME}/logs/hestiad.log`,
  quarantined: [],
});

export const channels: ChannelHandlers = {
  'daemon.status': status,

  'daemon.stop': () => {
    connection('disconnected');
    return { stopping: true };
  },
};
