import { members } from './core/members';
import { client } from './core/transport';
import type {
  PresenceInfo,
  PresenceSettings,
  PresenceStyle,
} from './generated/desktop';

export type {
  PresenceInfo,
  PresenceSettings,
  PresenceStyle,
} from './generated/desktop';

export const PRESENCE_STYLES = members<PresenceStyle>({
  minecraft: true,
  hestia: true,
});

export const presenceApi = {
  get: () => client.call<PresenceInfo>('presence', 'presence'),
  set: (settings: PresenceSettings) =>
    client.call<void>('presence', 'set_presence', { settings }),
};
