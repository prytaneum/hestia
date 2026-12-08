import { useContext as useReactContext } from 'react';
import { RootContext } from './context';
import { host } from './wire/client';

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
