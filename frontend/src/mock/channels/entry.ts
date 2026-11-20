/**
 * What a server and an instance answer identically, each a single channel that
 * names its side in an `EntryTarget`: the `entry.*` verbs, the installed
 * content pool (`contentChannels`) and the modpack verbs (./modpack).
 */

import type {
  ContentKind,
  EntryIcon,
  EntryTarget,
  IconSource,
  InstalledContent,
  JobSubject,
} from '@/api/types';
import { serverProcessId } from '@/lib/process-id';
import { jobIdOf, startJob, subjectOf } from '../job';
import * as catalog from '../state/catalog';
import * as content from '../state/content';
import * as entries from '../state/entries';
import * as processes from '../state/processes';
import { type ChannelHandlers, ok, str, strings, twinned } from '../support';

/** Resolves the entry a payload names to its stable id. */
export type Resolve = (payload: Record<string, unknown>) => string;

function entryOf(target: Partial<EntryTarget> = {}): {
  id: string;
  name: string;
} {
  const entry = target.entry ?? '';
  return target.kind === 'server'
    ? entries.findServer(entry)
    : entries.findInstance(entry);
}

/** The entry a payload's `target` names. */
export function targetEntry(payload: Record<string, unknown>): {
  id: string;
  name: string;
} {
  return entryOf(payload.target as Partial<EntryTarget> | undefined);
}

/** The job subject for the entry a payload's `target` names. */
export function targetSubject(payload: Record<string, unknown>): JobSubject {
  const target = payload.target as Partial<EntryTarget> | undefined;
  return subjectOf(
    target?.kind === 'server' ? 'server' : 'instance',
    targetEntry(payload).id,
  );
}

const kindOf = (payload: Record<string, unknown>): ContentKind =>
  (payload.kind as ContentKind) ?? 'mod';

export function entryChannels(): ChannelHandlers {
  return {
    'entry.flavors': (p) =>
      p.kind === 'server'
        ? { editions: catalog.serverCatalogue }
        : { editions: catalog.instanceCatalogue },
    'entry.versions': (p) => catalog.versionsFor(str(p, 'flavor')),
    'entry.loaders': (p) => catalog.loaders(str(p, 'flavor')),

    ...twinned({
      'server.rename': (p) => {
        const { id, name } = entries.rename(entryOf(p.target), str(p, 'name'));
        return { id, name };
      },

      'server.remove': (p) => {
        const list =
          p.kind === 'server' ? entries.listServers() : entries.listInstances();
        entries.removeEntry(entryOf(p).id, list);
        return ok();
      },

      'server.icon.set': (p) => {
        const entry: { id: string; icon?: EntryIcon } = targetEntry(p);
        const source = p.source as IconSource;
        entry.icon = {
          path: source.from === 'file' ? source.path : `${entry.id}/icon.png`,
          revision: Date.now(),
          generator: source.from === 'generated' ? source.generator : undefined,
        };
        return entry.icon;
      },

      'server.stop': (p) => {
        const { id } = entryOf(p.target);
        if (p.target?.kind === 'server') processes.stop(serverProcessId(id));
        else processes.stopSessions(id, p.session || undefined);
        return ok();
      },

      'server.logs': (p) => {
        const { id } = entryOf(p.target);
        const process =
          p.target?.kind === 'server'
            ? serverProcessId(id)
            : p.session || processes.sessionsOf(id).at(-1)?.id || '';
        return processes.logs(process, p.tail);
      },

      'server.config.list': (p) => ({
        entries: entries.entrySettings(entryOf(p).id),
        rules: [],
      }),
      'server.config.set': (p) => {
        const { id } = entryOf(p.target);
        entries.setEntrySetting(id, str(p, 'key'), str(p, 'value'));
        return ok();
      },
    }),
  };
}

function contentJob(
  verb: 'add' | 'update' | 'set_version',
  payload: Record<string, unknown>,
  done: () => InstalledContent[],
): { id: string } {
  return startJob({
    id: jobIdOf(payload, 'content'),
    channel:
      `${targetSubject(payload).kind}.content.${verb}` as 'server.content.add',
    subject: targetSubject(payload),
    steps: [
      { phase: 'resolving', detail: 'resolving versions' },
      { phase: 'content', detail: 'downloading' },
      { phase: 'content', detail: 'mirroring' },
    ],
    done: () => ({ items: done(), failures: [], warnings: [] }),
  });
}

export function contentChannels(): ChannelHandlers {
  const resolve = (payload: Record<string, unknown>) => targetEntry(payload).id;
  const add = (p: Record<string, unknown>) => {
    const id = resolve(p);
    const kind = kindOf(p);
    const items = Array.isArray(p.items)
      ? (p.items as Record<string, unknown>[])
      : [];
    return contentJob('add', p, () =>
      items.flatMap((item) => {
        const path = str(item, 'path');
        if (path) return [content.installFile(id, kind, path)];
        const ref = str(item, 'project') || str(item, 'url');
        return content.install(id, kind, [ref]);
      }),
    );
  };

  return {
    ...twinned({
      'server.content.list': (p) => content.listPool(resolve(p), kindOf(p)),

      'server.content.add': add,

      'server.content.remove': (p) => {
        content.remove(resolve(p), kindOf(p), strings(p, 'items'));
        return ok();
      },

      'server.content.enable': (p) => {
        content.setEnabled(
          resolve(p),
          kindOf(p),
          str(p, 'item'),
          p.enabled === true,
        );
        return ok();
      },

      'server.content.update': (p) =>
        contentJob('update', p, () =>
          str(p, 'path')
            ? content.updateFromFile(
                resolve(p),
                kindOf(p),
                strings(p, 'items')[0] ?? '',
                str(p, 'path'),
              )
            : content.update(resolve(p), kindOf(p), strings(p, 'items')),
        ),

      'server.content.set_version': (p) =>
        contentJob('set_version', p, () =>
          content.setVersion(
            resolve(p),
            kindOf(p),
            str(p, 'item'),
            str(p, 'version'),
          ),
        ),

      'server.content.matches': () => [],

      'server.content.check_updates': (p) =>
        content.updates(resolve(p), kindOf(p)),

      'server.content.hold': (p) => {
        content.setHeld(resolve(p), kindOf(p), str(p, 'item'), p.held === true);
        return ok();
      },
    }),

    'server.content.available_updates': () =>
      content.available(
        entries.listServers().map((s) => ({
          kind: 'server' as const,
          id: s.id,
          name: s.name,
        })),
      ),

    'instance.content.available_updates': () =>
      content.available(
        entries.listInstances().map((i) => ({
          kind: 'instance' as const,
          id: i.id,
          name: i.name,
        })),
      ),
  };
}
