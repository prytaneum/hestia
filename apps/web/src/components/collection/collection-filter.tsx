import { FunnelSimpleIcon } from '@phosphor-icons/react';
import { cn } from 'cn';

import type { Option } from '@/components/option-select';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { m } from '@/paraglide/messages.js';

const ALL = '';

export function CollectionFilter<V extends string>({
  title,
  label = m['app.filter.label'](),
  options,
  value,
  onChange,
}: {
  title: string;
  label?: string;
  options: Option<V>[];
  value: V | undefined;
  onChange: (value: V | undefined) => void;
}) {
  if (options.length < 2) return null;
  const filtered = value !== undefined;

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="ghost"
            size="icon"
            aria-label={label}
            title={label}
            className={cn(filtered ? 'text-ember' : 'text-muted-foreground')}
          />
        }
      >
        <FunnelSimpleIcon weight={filtered ? 'bold' : 'regular'} />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-44">
        <DropdownMenuGroup>
          <DropdownMenuLabel>{title}</DropdownMenuLabel>
          <DropdownMenuRadioGroup
            value={value ?? ALL}
            onValueChange={(next: string) =>
              onChange(options.find((option) => option.value === next)?.value)
            }
          >
            <DropdownMenuRadioItem value={ALL}>
              {m['app.filter.all']()}
            </DropdownMenuRadioItem>
            {options.map((option) => (
              <DropdownMenuRadioItem key={option.value} value={option.value}>
                {option.label}
              </DropdownMenuRadioItem>
            ))}
          </DropdownMenuRadioGroup>
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
