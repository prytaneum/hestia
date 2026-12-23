export interface Selection {
  paths: ReadonlySet<string>;
  active: string | null;
  anchor: string | null;
}

export const NO_SELECTION: Selection = {
  paths: new Set(),
  active: null,
  anchor: null,
};

export function selectOnly(...paths: string[]): Selection {
  const last = paths.at(-1) ?? null;
  return { paths: new Set(paths), active: last, anchor: last };
}

export function toggleSelected({ paths }: Selection, path: string): Selection {
  const next = new Set(paths);
  if (!next.delete(path)) next.add(path);
  return { paths: next, active: path, anchor: path };
}

export function extendSelection(
  { anchor }: Selection,
  order: string[],
  path: string,
): Selection {
  const start = anchor === null ? -1 : order.indexOf(anchor);
  if (start === -1) return selectOnly(path);
  const end = order.indexOf(path);
  return {
    paths: new Set(order.slice(Math.min(start, end), Math.max(start, end) + 1)),
    active: path,
    anchor,
  };
}

export function selectAll({ active }: Selection, order: string[]): Selection {
  const current = active ?? order[0] ?? null;
  return { paths: new Set(order), active: current, anchor: current };
}
