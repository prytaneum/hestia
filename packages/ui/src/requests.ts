import { type Context, rootOf } from './context';
import { host } from './wire/client';

/**
 * Asks the plugin's own WASM through its `ui-requests` export (10 s, no job). Pass `useContext()`
 * to ask about the view's entry; the host takes the entry from that view, never from `args`.
 */
export function request<T = unknown>(
  name: string,
  args: unknown = {},
  view?: Context,
): Promise<T> {
  return host().request(view ? rootOf(view) : null, name, args) as Promise<T>;
}

/** Runs one of the plugin's commands as a job and settles when it ends. */
export function run(command: string, args: unknown = {}): Promise<void> {
  return host().run(command, args);
}
