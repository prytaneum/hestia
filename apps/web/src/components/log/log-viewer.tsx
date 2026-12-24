import { TerminalWindowIcon } from '@phosphor-icons/react';
import { type ReactNode, useCallback, useMemo, useRef, useState } from 'react';

import { FilterChips, FilterMenu } from '@/components/filter-menu';
import { SearchInput } from '@/components/search-input';
import { Button } from '@/components/ui/button';
import { useShortcut } from '@/hooks/use-shortcut';
import { formatMoment } from '@/lib/format';
import type { LogRow } from '@/lib/log-lines';
import { m } from '@/paraglide/messages.js';

import { LogMenu, type LogSource } from './log-menu';
import { type LogPosition, LogView } from './log-view';

type LevelFilter = 'warn' | 'error';

const levelLabel: Record<LevelFilter, () => string> = {
  warn: m['app.log.warnings'],
  error: m['app.log.errors'],
};

const LEVELS: LevelFilter[] = ['warn', 'error'];

interface LogViewerProps {
  label: string;
  searchLabel: string;
  rows: LogRow[];
  empty: ReactNode;
  sources?: LogSource[];
  selected?: string | null;
  onSelect?: (id: string | null) => void;
  truncated?: boolean;
  footer?: (toEnd: () => void) => ReactNode;
}

export function LogViewer({ selected = null, ...props }: LogViewerProps) {
  return <Viewer key={selected} selected={selected} {...props} />;
}

function Viewer({
  label,
  searchLabel,
  rows,
  empty,
  sources = [],
  selected,
  onSelect,
  truncated,
  footer,
}: LogViewerProps) {
  const source = sources.find(({ id }) => id === selected);
  const live = !selected;
  const [search, setSearch] = useState('');
  const [levels, setLevels] = useState<LevelFilter[]>([]);
  const settled: LogPosition['at'] = source?.crash ? 'start' : 'end';
  const [position, setPosition] = useState<LogPosition>({ at: settled });
  const searchRef = useRef<HTMLInputElement>(null);
  useShortcut(
    'Ctrl+F',
    useCallback((event) => {
      event.preventDefault();
      searchRef.current?.select();
    }, []),
  );

  const query = search.trim().toLowerCase();
  const matching = useMemo(
    () =>
      query
        ? rows.filter(({ text }) => text.toLowerCase().includes(query))
        : rows,
    [rows, query],
  );
  const shown = useMemo(
    () =>
      levels.length > 0
        ? matching.filter(({ level }) => levels.some((id) => id === level))
        : matching,
    [matching, levels],
  );
  const options = useMemo(
    () =>
      LEVELS.map((id) => ({
        id,
        label: levelLabel[id](),
        count: new Set(
          matching.flatMap(({ level, entry }) => (level === id ? [entry] : [])),
        ).size,
      })),
    [matching],
  );
  const narrowed = levels.length > 0 || query !== '';

  const settle = () => setPosition({ at: settled });
  const filter = (next: LevelFilter[]) => {
    setLevels(next);
    settle();
  };
  const reset = (at: LogPosition['at']) => {
    setSearch('');
    setLevels([]);
    setPosition({ at });
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3">
      <div className="flex items-center gap-2">
        <SearchInput
          ref={searchRef}
          value={search}
          onChange={(next) => {
            setSearch(next);
            settle();
          }}
          placeholder={searchLabel}
          className="w-64"
        />
        {!source?.crash && (
          <FilterMenu options={options} value={levels} onChange={filter} />
        )}
        {onSelect && (
          <div className="ml-auto">
            <LogMenu sources={sources} selected={source} onSelect={onSelect} />
          </div>
        )}
      </div>
      <FilterChips
        options={options}
        value={levels}
        onChange={filter}
        shown={m['app.log.shown']({ shown: shown.length, count: rows.length })}
      />
      <div className="flex min-h-0 flex-1 flex-col border border-border bg-card">
        {truncated && (
          <p className="shrink-0 border-b border-border px-3 py-1.5 text-xs text-muted-foreground">
            {m['app.log.truncated']()}
          </p>
        )}
        {shown.length > 0 ? (
          <LogView
            label={label}
            rows={shown}
            query={query}
            position={position}
            live={live}
            onPick={narrowed ? (row) => reset(row.id) : undefined}
          />
        ) : (
          <div className="m-auto px-3 py-6 text-center text-xs text-muted-foreground">
            {rows.length === 0 ? empty : m['app.log.no_match']()}
          </div>
        )}
        {live ? (
          footer?.(() => reset('end'))
        ) : (
          <div className="flex h-9 shrink-0 items-center gap-2 border-t border-border pr-1.5 pl-3 text-xs text-muted-foreground">
            <span className="mr-auto truncate">
              {source &&
                (source.crash
                  ? source.detail
                  : m['app.log.started']({ time: formatMoment(source.at) }))}
            </span>
            <Button variant="ghost" size="xs" onClick={() => onSelect?.(null)}>
              <TerminalWindowIcon data-icon="inline-start" />
              {m['app.log.back_to_live']()}
            </Button>
          </div>
        )}
      </div>
    </div>
  );
}
