import { MagnifyingGlassIcon, SquaresFourIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { useRef, useState } from 'react';

import { EmptyState } from '@/components/empty-state';
import { SearchInput } from '@/components/search-input';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogTitle,
  DialogTrigger,
} from '@/components/ui/dialog';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import type { LineupItem } from '../model/lineup';
import { BrowseCanvas } from './browse-canvas';

const SEARCH_FROM = 12;

interface BrowseGroup {
  id: string;
  label: string;
  items: LineupItem[];
}

interface BrowseProps {
  groups: BrowseGroup[];
  selected: string;
  onSelect: (id: string) => void;
}

export function WardrobeBrowse({
  open,
  onOpenChange,
  onSelect,
  ...props
}: BrowseProps & {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogTrigger render={<Button variant="ghost" size="sm" />}>
        <SquaresFourIcon data-icon="inline-start" />
        {m['app.skins.browse.open']()}
      </DialogTrigger>
      <DialogContent className="flex h-[40rem] max-h-[calc(100dvh-2rem)] flex-col sm:max-w-3xl">
        <BrowseList
          {...props}
          onSelect={(id) => {
            onOpenChange(false);
            onSelect(id);
          }}
        />
      </DialogContent>
    </Dialog>
  );
}

function BrowseList({ groups, selected, onSelect }: BrowseProps) {
  const [query, setQuery] = useState('');
  const frames = useRef(new Map<string, HTMLElement>());
  const total = groups.reduce((sum, { items }) => sum + items.length, 0);
  const shown = groups
    .map((group) => ({
      ...group,
      items: group.items.filter(({ label }) => matchesQuery(query, label)),
    }))
    .filter(({ items }) => items.length > 0);

  return (
    <>
      <DialogTitle>
        {groups.length > 1 ? m['app.skins.browse.skins']() : groups[0]?.label}
      </DialogTitle>
      {total >= SEARCH_FROM && (
        <SearchInput
          value={query}
          onChange={setQuery}
          placeholder={m['app.skins.browse.search']()}
        />
      )}
      <div className="relative min-h-0 flex-1">
        <div className="flex h-full flex-col gap-6 overflow-y-auto">
          {shown.length === 0 && (
            <EmptyState
              icon={<MagnifyingGlassIcon />}
              title={m['app.skins.browse.no_match']()}
            />
          )}
          {shown.map(({ id, label, items }) => (
            <section key={id} className="flex flex-col gap-2">
              {groups.length > 1 && (
                <h3 className="text-xs text-muted-foreground">{label}</h3>
              )}
              <div className="grid grid-cols-[repeat(auto-fill,minmax(7.5rem,1fr))] gap-2">
                {items.map((item) => (
                  <BrowseTile
                    key={item.id}
                    item={item}
                    selected={item.id === selected}
                    onSelect={() => onSelect(item.id)}
                    onFrame={(element) => {
                      if (element) frames.current.set(item.id, element);
                      else frames.current.delete(item.id);
                    }}
                  />
                ))}
              </div>
            </section>
          ))}
        </div>
        <BrowseCanvas
          figures={shown.flatMap(({ items }) => items)}
          elements={frames}
        />
      </div>
    </>
  );
}

function BrowseTile({
  item,
  selected,
  onSelect,
  onFrame,
}: {
  item: LineupItem;
  selected: boolean;
  onSelect: () => void;
  onFrame: (element: HTMLElement | null) => void;
}) {
  return (
    <button
      type="button"
      aria-pressed={selected}
      onClick={onSelect}
      className={cn(
        'flex flex-col border outline-none focus-visible:border-ring',
        selected
          ? 'border-ember bg-ember/10'
          : 'border-transparent hover:bg-muted/50',
      )}
    >
      <span ref={onFrame} className="aspect-[15/19] w-full" />
      <span className="w-full truncate px-2 text-center text-xs font-medium">
        {item.label}
      </span>
      <span className="h-6 text-[11px] text-ember">
        {item.equipped && m['app.skins.equipped']()}
      </span>
    </button>
  );
}
