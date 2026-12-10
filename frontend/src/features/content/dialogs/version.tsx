import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';

import {
  type ContentMatch,
  type ContentVersion,
  content as contentApi,
  type InstalledContent,
} from '@/api';
import { SearchInput } from '@/components/controls/search-input';
import {
  AppDialog,
  DialogBody,
  DialogFooter,
} from '@/components/layout/dialog';
import { Button } from '@/components/ui/button';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { m } from '@/paraglide/messages.js';
import { contentQueries } from '@/queries/content';
import { filterVersions } from '../lib';
import { VersionList } from './version-list';

export function ContentVersionDialog({
  item,
  loaders,
  gameVersion,
  matches,
  matchesLoading,
  onOpenChange,
  onPick,
}: {
  item: InstalledContent | null;
  loaders: string[];
  gameVersion?: string;
  matches: ContentMatch[];
  matchesLoading: boolean;
  onOpenChange: (open: boolean) => void;
  onPick: (item: InstalledContent, version: ContentVersion) => void;
}) {
  const [search, setSearch] = useState('');
  const [pickedId, setPickedId] = useState<string | null>(null);
  const [chosen, setChosen] = useState<string | null>(null);

  const names = useQuery(contentQueries.sources()).data ?? [];
  const tracked = !!item?.projectId && item.source !== contentApi.LOCAL_SOURCE;
  const sources = [
    ...(tracked && item
      ? [{ source: item.source, project: item.projectId, title: item.title }]
      : []),
    ...matches
      .filter((match) => !tracked || match.project.source !== item?.source)
      .map(({ project }) => ({
        source: project.source,
        project: project.id,
        title: project.title,
      })),
  ];
  const active = sources.find((s) => s.source === chosen) ?? sources[0];
  const moving = !!active && active.source !== item?.source;
  const options = sources.map((s) => ({
    value: s.source,
    label: `${names.find((n) => n.id === s.source)?.name ?? s.source} · ${s.title}`,
  }));

  const versions = useQuery(
    contentQueries.versions({
      source: active?.source ?? '',
      project: active?.project ?? '',
      loaders,
      gameVersion,
    }),
  );
  const list = item ? (versions.data ?? []) : [];
  const shown = filterVersions(list, search);
  const picked = list.find((v) => v.id === pickedId) ?? null;

  const close = (next: boolean) => {
    if (!next) {
      setSearch('');
      setPickedId(null);
      setChosen(null);
    }
    onOpenChange(next);
  };

  return (
    <AppDialog
      open={item !== null}
      onOpenChange={close}
      title={m['content.change_version.title']({ name: item?.title ?? '' })}
      description={m['content.change_version.description']()}
    >
      <DialogBody className="flex flex-col gap-3">
        {(options.length > 1 || (moving && options.length > 0)) && (
          <div className="flex items-center gap-2">
            <span className="shrink-0 text-xs text-muted-foreground">
              {m['content.browse.source']()}
            </span>
            <Select
              items={options}
              value={active?.source}
              onValueChange={(value) => {
                setChosen(String(value));
                setPickedId(null);
              }}
            >
              <SelectTrigger size="sm" className="min-w-0 flex-1">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {options.map((option) => (
                  <SelectItem key={option.value} value={option.value}>
                    {option.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
        )}
        <SearchInput
          value={search}
          onChange={setSearch}
          placeholder={m['entry.create.filter_versions']()}
        />

        <VersionList
          versions={shown}
          pending={versions.isPending}
          notice={
            !active && !matchesLoading
              ? m['content.change_version.unrecognized']()
              : undefined
          }
          selectedId={pickedId ?? undefined}
          isCurrent={(v) => !moving && v.versionNumber === item?.versionNumber}
          onSelect={setPickedId}
        />
      </DialogBody>

      <DialogFooter>
        <Button variant="outline" onClick={() => close(false)}>
          {m['app.action.cancel']()}
        </Button>
        <Button
          disabled={
            !picked || (!moving && picked.versionNumber === item?.versionNumber)
          }
          onClick={() => {
            if (item && picked) onPick(item, picked);
            close(false);
          }}
        >
          {m['app.action.apply']()}
        </Button>
      </DialogFooter>
    </AppDialog>
  );
}
