import { createStore, type Store, useSelector } from '@tanstack/react-store';

export interface Contribution {
  id: string;
  order?: number;
}

export interface Registry<T extends Contribution> {
  store: Store<readonly T[]>;
  register: (...entries: T[]) => () => void;
  list: () => readonly T[];
}

const byOrder = (a: Contribution, b: Contribution) =>
  (a.order ?? 0) - (b.order ?? 0);

export function createRegistry<T extends Contribution>(): Registry<T> {
  const store = createStore<readonly T[]>([]);

  const register = (...entries: T[]) => {
    const ids = new Set(entries.map((entry) => entry.id));
    store.setState((current) =>
      [...current.filter((entry) => !ids.has(entry.id)), ...entries].sort(
        byOrder,
      ),
    );
    return () =>
      store.setState((current) =>
        current.filter((entry) => !entries.includes(entry)),
      );
  };

  return { store, register, list: () => store.state };
}

export function useRegistry<T extends Contribution>(
  registry: Registry<T>,
): readonly T[] {
  return useSelector(registry.store, (entries) => entries);
}
