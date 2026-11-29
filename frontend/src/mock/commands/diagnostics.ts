import { type Handlers, str } from '../support';

export const commands: Handlers = {
  log_write: (p) => {
    console.debug(`[mock:${str(p, 'level', 'info')}]`, str(p, 'message'));
    return null;
  },

  crash_report: (p) => {
    console.error(`[mock:crash] ${str(p, 'kind')}`, str(p, 'message'));
    return null;
  },
};
