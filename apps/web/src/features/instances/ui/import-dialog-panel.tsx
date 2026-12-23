import {
  FolderOpenIcon,
  FolderSimpleDashedIcon,
  MagnifyingGlassIcon,
  WarningIcon,
} from '@phosphor-icons/react';
import { useMemo, useState } from 'react';

import type { ImportCandidate, ImportSource } from '@/api/instance';
import { dialogApi } from '@/api/native/dialog';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { SearchInput } from '@/components/search-input';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { DialogFooter } from '@/components/ui/dialog';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { errorMessage } from '@/lib/errors';
import { matchesQuery } from '@/lib/matches-query';
import { nameKey, nameKeys } from '@/lib/names';
import { m } from '@/paraglide/messages.js';

import {
  chosenRunsOn,
  defaultSelection,
  isImportable,
  type RunsOnChoice,
} from '../model/imports';
import { useImportCandidates, useImportInstance } from '../queries/imports';
import { useInstances } from '../queries/instances';
import { ImportRow } from './import-dialog-row';

const SEARCH_THRESHOLD = 8;
const SKELETON_KEYS = ['a', 'b', 'c', 'd'];

export function ImportPanel({
  source,
  root,
  onRoot,
  onDone,
}: {
  source: ImportSource;
  root: string | null;
  onRoot: (root: string) => void;
  onDone: () => void;
}) {
  const candidates = useImportCandidates(source.id, root);
  const instances = useInstances().data;
  const existing = useMemo(() => nameKeys(instances ?? []), [instances]);
  const list = candidates.data ?? [];
  const [picked, setPicked] = useState<ReadonlySet<string> | null>(null);
  const selected = picked ?? defaultSelection(list, existing);
  const [choices, setChoices] = useState<Record<string, RunsOnChoice>>({});
  const [query, setQuery] = useState('');
  const [errors, setErrors] = useState<ReadonlyMap<string, unknown>>(new Map());
  const [running, setRunning] = useState(false);
  const importInstance = useImportInstance();

  const pickRoot = async () => {
    const path = await dialogApi.pickFolder(
      source.name === null
        ? m['app.instances.import.folder.choose_title']()
        : m['app.instances.import.choose_title']({ name: source.name }),
      root ?? undefined,
    );
    if (path) onRoot(path);
  };

  const importable = list.filter((candidate) =>
    isImportable(candidate, choices[candidate.folder]),
  );
  const shown = list.filter((candidate) =>
    matchesQuery(query, candidate.name, candidate.gameVersion ?? ''),
  );
  const chosen = importable.filter((candidate) =>
    selected.has(candidate.folder),
  );
  const allChosen =
    importable.length > 0 && chosen.length === importable.length;

  const toggle = (folder: string, on: boolean) => {
    const next = new Set(selected);
    if (on) next.add(folder);
    else next.delete(folder);
    setPicked(next);
  };

  const choose = (candidate: ImportCandidate, choice: RunsOnChoice) => {
    setChoices({ ...choices, [candidate.folder]: choice });
    toggle(candidate.folder, isImportable(candidate, choice));
  };

  const run = async () => {
    if (!root) return;
    setRunning(true);
    const failed = new Map<string, unknown>();
    for (const candidate of chosen) {
      try {
        await importInstance.mutateAsync({
          source: source.id,
          root,
          folder: candidate.folder,
          runsOn: chosenRunsOn(candidate, choices[candidate.folder]),
        });
      } catch (error) {
        failed.set(candidate.folder, error);
      }
    }
    setRunning(false);
    setErrors(failed);
    if (failed.size === 0) onDone();
    else setPicked(new Set(failed.keys()));
  };

  const chooseButton = (label: string) => (
    <Button variant="outline" size="sm" onClick={pickRoot}>
      <FolderOpenIcon data-icon="inline-start" />
      {label}
    </Button>
  );

  const body = !root ? (
    <EmptyState
      className="py-12"
      icon={<FolderSimpleDashedIcon />}
      title={
        source.name === null
          ? m['app.instances.import.folder.choose_title']()
          : m['app.instances.import.not_found_title']({ name: source.name })
      }
      description={
        source.name === null
          ? m['app.instances.import.folder.description']()
          : m['app.instances.import.not_found_description']({
              name: source.name,
            })
      }
      action={chooseButton(m['app.instances.import.choose_folder']())}
    />
  ) : candidates.error ? (
    <EmptyState
      className="py-12"
      icon={<WarningIcon />}
      title={m['app.instances.import.unreadable_title']()}
      description={errorMessage(candidates.error)}
      action={chooseButton(m['app.instances.import.choose_other']())}
    />
  ) : (
    <QueryState
      query={candidates}
      pending={
        <div className="flex flex-col gap-2 p-5">
          {SKELETON_KEYS.map((key) => (
            <Skeleton key={key} className="h-12" />
          ))}
        </div>
      }
      empty={
        <EmptyState
          className="py-12"
          icon={<FolderSimpleDashedIcon />}
          title={m['app.instances.import.empty_title']()}
          description={
            source.name === null
              ? m['app.instances.import.folder.empty_description']()
              : m['app.instances.import.empty_description']({
                  name: source.name,
                })
          }
          action={chooseButton(m['app.instances.import.choose_other']())}
        />
      }
    >
      {() => (
        <>
          <div className="flex shrink-0 items-center gap-3 border-b border-border px-5 py-2">
            <Checkbox
              checked={allChosen}
              indeterminate={chosen.length > 0 && !allChosen}
              disabled={importable.length === 0 || running}
              aria-label={m['app.instances.import.select_all']()}
              onCheckedChange={(on) =>
                setPicked(
                  new Set(
                    on ? importable.map((candidate) => candidate.folder) : [],
                  ),
                )
              }
            />
            <span className="text-xs text-muted-foreground tabular-nums">
              {m['app.instances.import.selected_count']({
                selected: String(chosen.length),
                total: String(importable.length),
              })}
            </span>
            {list.length > SEARCH_THRESHOLD && (
              <SearchInput
                value={query}
                onChange={setQuery}
                placeholder={m['app.instances.import.search']()}
                className="ml-auto w-56"
              />
            )}
          </div>
          {shown.length === 0 ? (
            <EmptyState
              className="py-12"
              icon={<MagnifyingGlassIcon />}
              title={m['app.instances.import.none_match']()}
            />
          ) : (
            <ul className="min-h-0 flex-1 divide-y divide-border overflow-y-auto">
              {shown.map((candidate: ImportCandidate) => (
                <ImportRow
                  key={candidate.folder}
                  candidate={candidate}
                  choice={choices[candidate.folder]}
                  checked={selected.has(candidate.folder)}
                  duplicate={existing.has(nameKey(candidate.name))}
                  error={errors.get(candidate.folder)}
                  disabled={running}
                  onCheckedChange={(on) => toggle(candidate.folder, on)}
                  onChoice={(choice) => choose(candidate, choice)}
                />
              ))}
            </ul>
          )}
        </>
      )}
    </QueryState>
  );

  return (
    <>
      {root && (
        <div className="flex shrink-0 items-center gap-2 border-b border-border px-5 py-2">
          <FolderOpenIcon className="size-4 shrink-0 text-muted-foreground" />
          <span
            className="min-w-0 flex-1 truncate font-mono text-xs text-muted-foreground"
            title={root}
          >
            {root}
          </span>
          <Button
            variant="ghost"
            size="sm"
            disabled={running}
            onClick={pickRoot}
          >
            {m['app.instances.import.change_folder']()}
          </Button>
        </div>
      )}
      <div className="flex min-h-64 flex-1 flex-col overflow-hidden">
        {body}
      </div>
      <DialogFooter className="m-0 flex shrink-0 items-center gap-2 border-t border-border px-5 py-3">
        <p className="mr-auto text-xs text-muted-foreground">
          {m['app.instances.import.sync_note']()}
        </p>
        <Button variant="outline" disabled={running} onClick={onDone}>
          {m['app.action.cancel']()}
        </Button>
        <Button
          variant="ember"
          disabled={chosen.length === 0 || running}
          onClick={run}
        >
          {running && <Spinner data-icon="inline-start" />}
          {m['app.instances.import.submit']({ count: String(chosen.length) })}
        </Button>
      </DialogFooter>
    </>
  );
}
