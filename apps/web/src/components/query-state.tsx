import type { ReactNode } from 'react';

import { ErrorText } from './error-text';

export interface QueryLike<T> {
  isPending: boolean;
  error: unknown;
  data: T | undefined;
}

function isEmptyArray(data: unknown): boolean {
  return Array.isArray(data) && data.length === 0;
}

export function QueryState<T>({
  query,
  pending = null,
  empty,
  isEmpty = isEmptyArray,
  children,
}: {
  query: QueryLike<T>;
  pending?: ReactNode;
  empty?: ReactNode;
  isEmpty?: (data: T) => boolean;
  children: (data: T) => ReactNode;
}) {
  if (query.isPending) return pending;
  if (query.data === undefined) return <ErrorText error={query.error} />;
  if (empty !== undefined && isEmpty(query.data)) return empty;
  return children(query.data);
}
