import type { Handlers } from '../support';

let maximized = false;

const noop = () => null;

export const commands: Handlers = {
  'plugin:window|is_maximized': () => maximized,
  'plugin:window|maximize': () => {
    maximized = true;
    return null;
  },
  'plugin:window|unmaximize': () => {
    maximized = false;
    return null;
  },
  'plugin:window|toggle_maximize': () => {
    maximized = !maximized;
    return null;
  },
  'plugin:window|minimize': noop,
  'plugin:window|hide': noop,
  'plugin:window|show': noop,
  'plugin:window|set_focus': noop,
  'plugin:window|close': noop,
  'plugin:window|destroy': noop,
  'plugin:window|start_dragging': noop,
};
