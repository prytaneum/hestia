export interface MajorGroup<T> {
  major: number;
  items: T[];
}

export function groupByMajor<T>(
  items: T[],
  majorOf: (item: T) => number,
): MajorGroup<T>[] {
  const groups = new Map<number, T[]>();
  for (const item of items) {
    const major = majorOf(item);
    groups.set(major, [...(groups.get(major) ?? []), item]);
  }
  return [...groups]
    .map(([major, grouped]) => ({ major, items: grouped }))
    .sort((a, b) => b.major - a.major);
}
