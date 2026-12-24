import { type ReactNode, useMemo, useState } from 'react';

import {
  Combobox,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxItem,
  ComboboxList,
  useComboboxAnchor,
} from '@/components/ui/combobox';
import { InputGroupAddon } from '@/components/ui/input-group';
import { m } from '@/paraglide/messages.js';

import { searchVersions } from '../model/version';

export interface VersionOption {
  id: string;
  tag?: string;
  detail?: string;
}

export function VersionCombobox({
  id,
  options,
  value,
  disabled,
  onChange,
  footer,
}: {
  id: string;
  options: VersionOption[];
  value: string | null;
  disabled?: boolean;
  onChange: (version: string) => void;
  footer?: ReactNode;
}) {
  const anchor = useComboboxAnchor();
  const [query, setQuery] = useState('');
  const selected = options.find((option) => option.id === value) ?? null;
  const shown = useMemo(
    () => (query.trim() ? searchVersions(options, query) : options),
    [options, query],
  );

  return (
    <Combobox
      items={options}
      filteredItems={shown}
      value={selected}
      disabled={disabled}
      autoHighlight
      itemToStringLabel={(option: VersionOption) => option.id}
      isItemEqualToValue={(a: VersionOption, b: VersionOption) => a.id === b.id}
      onInputValueChange={(next, { reason }) =>
        setQuery(reason === 'input-change' ? next : '')
      }
      onValueChange={(next: VersionOption | null) => {
        if (next) onChange(next.id);
      }}
    >
      <div ref={anchor}>
        <ComboboxInput
          id={id}
          className="w-full"
          disabled={disabled}
          spellCheck={false}
          onFocus={(event) => event.currentTarget.select()}
          onKeyDown={(event) => {
            if (event.key === 'Enter' && shown.length === 0) {
              event.preventDefault();
              event.preventBaseUIHandler();
            }
          }}
        >
          {selected?.tag && !query && (
            <InputGroupAddon align="inline-end" className="order-2 pr-1">
              {selected.tag}
            </InputGroupAddon>
          )}
        </ComboboxInput>
      </div>
      <ComboboxContent anchor={anchor} className="data-[chips=true]:min-w-72">
        <ComboboxEmpty>{m['app.instances.create.no_versions']()}</ComboboxEmpty>
        <ComboboxList>
          {(option: VersionOption) => (
            <ComboboxItem
              key={option.id}
              value={option}
              className="pr-2 [contain-intrinsic-size:auto_2rem] [content-visibility:auto] aria-selected:bg-ember/10! aria-selected:data-highlighted:bg-ember/15! aria-selected:*:last:hidden"
            >
              <span className="font-mono">{option.id}</span>
              <span className="min-w-0 flex-1 truncate text-[11px] text-muted-foreground">
                {option.tag}
              </span>
              <span className="shrink-0 text-[11px] text-muted-foreground tabular-nums">
                {option.detail}
              </span>
            </ComboboxItem>
          )}
        </ComboboxList>
        {footer}
      </ComboboxContent>
    </Combobox>
  );
}
