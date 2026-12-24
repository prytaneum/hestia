import {
  CaretDownIcon,
  CheckIcon,
  FileTextIcon,
  TerminalWindowIcon,
  WarningCircleIcon,
} from '@phosphor-icons/react';
import { cn } from 'cn';

import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { capitalize, formatClock, formatDay } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

export interface LogSource {
  id: string;
  at: string;
  detail: string;
  crash: boolean;
}

export function LogMenu({
  sources,
  selected,
  onSelect,
}: {
  sources: LogSource[];
  selected: LogSource | undefined;
  onSelect: (id: string | null) => void;
}) {
  const Glyph = !selected
    ? TerminalWindowIcon
    : selected.crash
      ? WarningCircleIcon
      : FileTextIcon;
  const label = m['app.log.choose']();
  const days = [...new Set(sources.map(({ at }) => formatDay(at)))];

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="ghost"
            className="max-w-64 shrink-0 text-muted-foreground"
            title={label}
          />
        }
      >
        <Glyph
          data-icon="inline-start"
          className={cn(selected?.crash && 'text-destructive')}
        />
        <span className="truncate">
          {selected
            ? `${capitalize(formatDay(selected.at))}, ${formatClock(selected.at)}`
            : m['app.log.live']()}
        </span>
        <CaretDownIcon data-icon="inline-end" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="max-h-80 w-72">
        <DropdownMenuItem onClick={() => onSelect(null)}>
          <TerminalWindowIcon />
          {m['app.log.live']()}
          <CheckIcon className={cn('ml-auto', selected && 'invisible')} />
        </DropdownMenuItem>
        {days.map((day) => (
          <DropdownMenuGroup key={day}>
            <DropdownMenuSeparator />
            <DropdownMenuLabel>{capitalize(day)}</DropdownMenuLabel>
            {sources
              .filter(({ at }) => formatDay(at) === day)
              .map((source) => (
                <SourceItem
                  key={source.id}
                  source={source}
                  selected={source.id === selected?.id}
                  onSelect={onSelect}
                />
              ))}
          </DropdownMenuGroup>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function SourceItem({
  source: { id, at, detail, crash },
  selected,
  onSelect,
}: {
  source: LogSource;
  selected: boolean;
  onSelect: (id: string) => void;
}) {
  const Glyph = crash ? WarningCircleIcon : FileTextIcon;
  return (
    <DropdownMenuItem onClick={() => onSelect(id)}>
      <Glyph className={cn(crash && 'text-destructive')} />
      <span className="shrink-0 tabular-nums">{formatClock(at)}</span>
      <span
        className={cn(
          'min-w-0 flex-1 truncate text-right',
          crash ? 'text-destructive' : 'text-muted-foreground',
        )}
        title={detail}
      >
        {detail}
      </span>
      <CheckIcon className={cn(!selected && 'invisible')} />
    </DropdownMenuItem>
  );
}
