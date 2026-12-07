import { useContext as useReactContext } from 'react';
import { RootContext } from './context';
import { host } from './wire/client';

/**
 * Asks the plugin's own WASM through its `ui-requests` export (10 s, no job), about no entry. In a
 * view, `useRequest()` asks about the view's entry instead.
 */
export function request<T = unknown>(
  name: string,
  args: unknown = {},
): Promise<T> {
  return host().request(null, name, args) as Promise<T>;
}

/**
 * `request` bound to the view that calls the hook. The host adds the entry of the view it drew
 * for that root; nothing in `args` can name one.
 */
export function useRequest(): <T = unknown>(
  name: string,
  args?: unknown,
) => Promise<T> {
  const root = useReactContext(RootContext);
  if (root === null) {
    throw new Error('useRequest needs a component Hestia renders');
  }
  return <T = unknown>(name: string, args: unknown = {}) =>
    host().request(root, name, args) as Promise<T>;
}

/** Runs one of the plugin's commands as a job and settles when it ends. */
export function run(command: string, args: unknown = {}): Promise<void> {
  return host().run(command, args);
}

/**
 * Opens one of the plugin's own pages (`/plugins/<id>/<page>`), the library, Hestia's settings or
 * an entry in the plugin's scope. Any other path is refused with a thrown `denied`.
 */
export function navigate(path: string): Promise<void> {
  return host().navigate(path);
}
