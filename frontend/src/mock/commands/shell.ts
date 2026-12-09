import { connection } from '../bus';
import { status } from '../channels/app';
import type { Handlers } from '../support';

export const commands: Handlers = {
  start_daemon: () => {
    connection('connected');
    return status();
  },

  relaunch_daemon: () => {
    connection('connected');
    return status();
  },

  pending_archive: () => null,

  image_token: () => 'mock',

  frame_shown: () => undefined,

  frame_visible: () => undefined,

  frame_beat: () => undefined,

  frame_hung: () => [],
};
