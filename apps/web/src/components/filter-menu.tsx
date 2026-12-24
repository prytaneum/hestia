import { FunnelSimpleIcon, XIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { Fragment, type ReactNode } from 'react';

import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { m } from '@/paraglide/messages.js';

export interface FilterOption<T extends string> {
  id: T;
  label: string;
  count: number;
  group?: string;
}

interface FilterProps<T extends string> {
  options: FilterOption<T>[];
  value: T[];
  onChange: (value: T[]) => void;
}

export function FilterMenu<T extends string>({
  options,
  value,
  onChange,
}: FilterProps<T>) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="ghost"
            className={cn(value.length === 0 && 'text-muted-foreground')}
          />
        }
      >
        <FunnelSimpleIcon data-icon="inline-start" />
        {m['app.filter.menu']()}
        {value.length > 0 && (
          <span className="bg-ember px-1.5 text-[10px] font-semibold text-ember-foreground tabular-nums">
            {value.length}
          </span>
        )}
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-48">
        {options.map(({ id, label, count, group }, index) => {
          const checked = value.includes(id);
          return (
            <Fragment key={id}>
              {index > 0 && options[index - 1].group !== group && (
                <DropdownMenuSeparator />
              )}
              <DropdownMenuCheckboxItem
                checked={checked}
                closeOnClick={false}
                className={cn(
                  count === 0 && !checked && 'text-muted-foreground',
                )}
                onCheckedChange={(next) =>
                  onChange(
                    next ? [...value, id] : value.filter((item) => item !== id),
                  )
                }
              >
                {label}
                <span className="ml-auto text-muted-foreground tabular-nums">
                  {count}
                </span>
              </DropdownMenuCheckboxItem>
            </Fragment>
          );
        })}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export function FilterChips<T extends string>({
  options,
  value,
  onChange,
  shown,
}: FilterProps<T> & { shown: ReactNode }) {
  if (value.length === 0) return null;
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {options
        .filter(({ id }) => value.includes(id))
        .map(({ id, label }) => (
          <Button
            key={id}
            variant="secondary"
            size="xs"
            aria-label={m['app.filter.remove']({ name: label })}
            onClick={() => onChange(value.filter((item) => item !== id))}
          >
            {label}
            <XIcon data-icon="inline-end" className="text-muted-foreground" />
          </Button>
        ))}
      <Button
        variant="link"
        size="xs"
        className="text-muted-foreground"
        onClick={() => onChange([])}
      >
        {m['app.filter.clear_all']()}
      </Button>
      <span className="ml-auto text-xs text-muted-foreground tabular-nums">
        {shown}
      </span>
    </div>
  );
}
