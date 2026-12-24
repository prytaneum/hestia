export interface Selection {
  ids: ReadonlySet<string>;
  active: string | null;
  anchor: string | null;
}

export const NO_SELECTION: Selection = {
  ids: new Set(),
  active: null,
  anchor: null,
};

export function selectOnly(...ids: string[]): Selection {
  const last = ids.at(-1) ?? null;
  return { ids: new Set(ids), active: last, anchor: last };
}

export function toggleSelected({ ids }: Selection, id: string): Selection {
  const next = new Set(ids);
  if (!next.delete(id)) next.add(id);
  return { ids: next, active: id, anchor: id };
}

export function extendSelection(
  { anchor }: Selection,
  order: string[],
  id: string,
): Selection {
  const start = anchor === null ? -1 : order.indexOf(anchor);
  if (start === -1) return selectOnly(id);
  const end = order.indexOf(id);
  return {
    ids: new Set(order.slice(Math.min(start, end), Math.max(start, end) + 1)),
    active: id,
    anchor,
  };
}

export function selectAll({ active }: Selection, order: string[]): Selection {
  const current = active ?? order[0] ?? null;
  return { ids: new Set(order), active: current, anchor: current };
}
