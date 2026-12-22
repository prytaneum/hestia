export const members = <T extends string>(all: Record<T, true>) =>
  Object.keys(all) as T[];
