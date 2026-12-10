import { queryOptions } from '@tanstack/react-query';
import type {
  ConfigEntry,
  EntryIcon,
  EntryKind,
  EntryRenamed,
  IconSource,
} from '../api';
import * as api from '../api/entry';
import { entryScope, entryTarget } from './core/keys';
import { mutation } from './core/mutation';

export const entryQueries = {
  config: (kind: EntryKind, id: string) =>
    queryOptions({
      queryKey: entryScope(kind).config(id),
      queryFn: () => api.config.list(entryTarget(kind, id)),
    }),
};

export const entryMutations = {
  rename: (kind: EntryKind, id: string) => {
    const scope = entryScope(kind);
    return mutation<EntryRenamed, string>({
      mutationKey: [...scope.detail(id), 'rename'],
      mutationFn: (name) => api.rename(entryTarget(kind, id), name),
      invalidates: () => [scope.list(), scope.detail(id), scope.info(id)],
    });
  },
  remove: (kind: EntryKind, id: string) => {
    const scope = entryScope(kind);
    return mutation({
      mutationKey: [...scope.detail(id), 'remove'],
      mutationFn: () => api.remove(entryTarget(kind, id)),
      invalidates: () => [scope.list()],
    });
  },
  stop: (kind: EntryKind, id: string) => {
    const scope = entryScope(kind);
    return mutation<void, { session?: string }>({
      mutationKey: [...scope.detail(id), 'stop'],
      mutationFn: ({ session }) => api.stop(entryTarget(kind, id), session),
      invalidates: () => [scope.list(), scope.detail(id)],
    });
  },
  setIcon: (kind: EntryKind) => {
    const scope = entryScope(kind);
    return mutation<EntryIcon, { id: string; source: IconSource }>({
      mutationKey: [...scope.all, 'icon', 'set'],
      mutationFn: ({ id, source }) =>
        api.setIcon(entryTarget(kind, id), source),
      invalidates: ({ id }) => [scope.list(), scope.detail(id)],
    });
  },
  setConfig: (kind: EntryKind, id: string) => {
    const scope = entryScope(kind);
    return mutation<void, ConfigEntry>({
      mutationKey: [...scope.detail(id), 'config', 'set'],
      mutationFn: ({ key, value }) =>
        api.config.set(entryTarget(kind, id), key, value),
      invalidates: () => [scope.config(id)],
    });
  },
};
