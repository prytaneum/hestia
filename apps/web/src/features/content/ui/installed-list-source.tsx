import { CaretDownIcon } from '@phosphor-icons/react';

import type { ContentSource, ProviderId } from '@/api/content';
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

export function SourcePicker({
  source,
  sources,
  nameOf,
  disabled,
  onChange,
}: {
  source: ContentSource;
  sources: ContentSource[];
  nameOf: (provider: ProviderId) => string;
  disabled: boolean;
  onChange: (provider: ProviderId) => void;
}) {
  const name = nameOf(source.provider);
  if (sources.length < 2) return <span className="truncate">{name}</span>;

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="ghost"
            size="xs"
            className="-ml-2.25 min-w-0 font-normal text-muted-foreground"
            disabled={disabled}
            title={m['app.content.update_from']()}
          />
        }
      >
        <span className="truncate">{name}</span>
        <CaretDownIcon data-icon="inline-end" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="w-40">
        <DropdownMenuGroup>
          <DropdownMenuLabel>
            {m['app.content.update_from']()}
          </DropdownMenuLabel>
          <DropdownMenuRadioGroup
            value={source.provider}
            onValueChange={(next: ProviderId) => {
              if (next !== source.provider) onChange(next);
            }}
          >
            {sources.map(({ provider }) => (
              <DropdownMenuRadioItem
                key={provider}
                value={provider}
                closeOnClick
              >
                {nameOf(provider)}
              </DropdownMenuRadioItem>
            ))}
          </DropdownMenuRadioGroup>
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
