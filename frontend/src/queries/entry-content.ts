/**
 * The content installed in an entry, for servers and instances alike: one
 * read per question and one mutation per operation, the side chosen by the
 * `kind` argument. Keys stay per entry and nest under its stable id.
 */
import { queryOptions } from '@tanstack/react-query';
import { m } from '@/paraglide/messages.js';
import type {
  ContentAddInput,
  ContentDone,
  ContentKind,
  EntryKind,
} from '../api';
import * as api from '../api/content';
import { mutation } from './core';
import { type JobOutcome, jobMutation, subjectName } from './jobs';
import { entryScope, entryTarget, keys } from './keys';

/** Silent unless an item failed or something went ahead degraded: the rows already show what landed. */
function failuresOutcome(
  title: string,
  { items, failures, warnings }: ContentDone,
): JobOutcome | null {
  if (failures.length === 0 && warnings.length === 0) return null;
  return {
    title,
    warnings,
    failures: {
      failed: failures.length,
      total: items.length + failures.length,
    },
  };
}

const UPDATES_STALE_MS = 10 * 60_000;

export const entryContentQueries = {
  list: (kind: EntryKind, id: string, contentKind: ContentKind) =>
    queryOptions({
      queryKey: entryScope(kind).contentList(id, contentKind),
      queryFn: () => api.list(entryTarget(kind, id), contentKind),
    }),
  matches: (
    kind: EntryKind,
    id: string,
    contentKind: ContentKind,
    item: string,
  ) =>
    queryOptions({
      queryKey: entryScope(kind).contentMatches(id, contentKind, item),
      queryFn: () => api.matches(entryTarget(kind, id), contentKind, item),
      enabled: item.length > 0,
    }),
  /**
   * Checked as the tab opens, like a mod menu: the daemon answers from its
   * own recent checks and asks upstream only past its TTL, in bulk.
   */
  updates: (kind: EntryKind, id: string, contentKind: ContentKind) =>
    queryOptions({
      queryKey: entryScope(kind).contentUpdates(id, contentKind),
      queryFn: () => api.checkUpdates(entryTarget(kind, id), contentKind),
      staleTime: UPDATES_STALE_MS,
      retry: false,
    }),
};

export const entryContentMutations = {
  /** Refused on a running or busy entry. */
  add: (kind: EntryKind, id: string) =>
    jobMutation<ContentDone, ContentAddInput>({
      mutationKey: [...entryScope(kind).content(id), 'add'],
      meta: () => ({
        channel: `${kind}.content.add`,
        subject: { kind, id },
      }),
      run: (spec, job) => api.add(entryTarget(kind, id), spec, job),
      invalidates: () => invalidates(kind, id),
      notify: {
        done: (done) =>
          failuresOutcome(
            m['app.toast.content_added']({
              name: subjectName({ kind, id }),
            }),
            done,
          ),
      },
    }),
  /** One call for the whole batch; a name matching nothing removes none. */
  remove: (kind: EntryKind, id: string) =>
    mutation<void, { kind: ContentKind; items: string[]; worlds?: string[] }>({
      mutationKey: [...entryScope(kind).content(id), 'remove'],
      mutationFn: ({ kind: contentKind, items, worlds }) =>
        api.remove(entryTarget(kind, id), contentKind, items, worlds),
      invalidates: () => invalidates(kind, id),
    }),
  /**
   * `items` empty updates every platform-sourced item of the kind; a `path`
   * updates the one named local item from that file.
   */
  update: (kind: EntryKind, id: string) =>
    jobMutation<
      ContentDone,
      { kind: ContentKind; items: string[]; path?: string }
    >({
      mutationKey: [...entryScope(kind).content(id), 'update'],
      meta: () => ({
        channel: `${kind}.content.update`,
        subject: { kind, id },
      }),
      run: ({ kind: contentKind, items, path = '' }, job) =>
        api.update(entryTarget(kind, id), contentKind, items, path, job),
      invalidates: () => invalidates(kind, id),
      notify: {
        done: (done) =>
          failuresOutcome(
            m['app.toast.content_updated']({
              name: subjectName({ kind, id }),
            }),
            done,
          ),
      },
    }),
  /** Ask upstream now, past the daemon's TTL, then reread the answer. */
  refreshUpdates: (kind: EntryKind, id: string) =>
    mutation<void, ContentKind>({
      mutationKey: [...entryScope(kind).content(id), 'refresh-updates'],
      mutationFn: async (contentKind) => {
        await api.checkUpdates(entryTarget(kind, id), contentKind, true);
      },
      invalidates: (contentKind) => [
        entryScope(kind).contentUpdates(id, contentKind),
        keys.content.available(),
      ],
    }),
  hold: (kind: EntryKind, id: string) =>
    mutation<void, { kind: ContentKind; item: string; held: boolean }>({
      mutationKey: [...entryScope(kind).content(id), 'hold'],
      mutationFn: ({ kind: contentKind, item, held }) =>
        api.hold(entryTarget(kind, id), contentKind, item, held),
      invalidates: () => [...invalidates(kind, id), keys.content.available()],
    }),
  enable: (kind: EntryKind, id: string) =>
    mutation<
      void,
      { kind: ContentKind; item: string; enabled: boolean; worlds?: string[] }
    >({
      mutationKey: [...entryScope(kind).content(id), 'enable'],
      mutationFn: ({ kind: contentKind, item, enabled, worlds }) =>
        api.enable(entryTarget(kind, id), contentKind, item, enabled, worlds),
      invalidates: () => invalidates(kind, id),
    }),
  setVersion: (kind: EntryKind, id: string) =>
    jobMutation<
      ContentDone,
      { kind: ContentKind; item: string; version: string; source: string }
    >({
      mutationKey: [...entryScope(kind).content(id), 'set-version'],
      meta: () => ({
        channel: `${kind}.content.set_version`,
        subject: { kind, id },
      }),
      run: ({ kind: contentKind, item, version, source }, job) =>
        api.setVersion(
          entryTarget(kind, id),
          contentKind,
          item,
          version,
          source,
          job,
        ),
      invalidates: () => invalidates(kind, id),
      notify: {
        done: (done) =>
          failuresOutcome(
            m['app.toast.content_updated']({
              name: subjectName({ kind, id }),
            }),
            done,
          ),
      },
    }),
};

function invalidates(kind: EntryKind, id: string) {
  const scope = entryScope(kind);
  return [scope.content(id), scope.info(id), keys.content.available()];
}
