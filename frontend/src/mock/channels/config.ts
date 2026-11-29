import * as settings from '../state/settings';
import { type ChannelHandlers, ok, str } from '../support';

export const channels: ChannelHandlers = {
  'config.get': (p) => ({ value: settings.get(str(p, 'key')) }),
  'config.list': () => ({ entries: settings.all() }),
  'config.set': (p) => {
    settings.set(str(p, 'key'), p.value);
    return ok();
  },
};
