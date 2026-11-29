import { player } from '../channels/account';
import type { Handlers } from '../support';

export const commands: Handlers = {
  account_login_sisu: () => player,
};
