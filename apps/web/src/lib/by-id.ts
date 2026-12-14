export type ById<T> = Record<string, T>;

export function byId<T>(items: (T & { id: string })[]): ById<T> {
  return Object.fromEntries(items.map(({ id, ...rest }) => [id, rest as T]));
}

export function withEntry<T>(
  record: ById<T>,
  id: string,
  value: NoInfer<T> | null,
): ById<T> {
  const { [id]: _, ...rest } = record;
  return value === null ? rest : { ...rest, [id]: value };
}
