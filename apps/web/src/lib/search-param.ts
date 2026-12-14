import { isOneOf } from './is-one-of';

export function enumParam<T extends string>(
  values: readonly T[],
  fallback?: T,
): (value: unknown) => T | undefined {
  return (value) =>
    isOneOf(values, value) && value !== fallback ? value : undefined;
}
