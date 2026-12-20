import { Radio } from '@base-ui/react/radio';
import { useId } from 'react';

import type { GeneratedIcon } from '@/api/instance';
import { RadioGroup } from '@/components/ui/radio-group';
import { m } from '@/paraglide/messages.js';

import {
  backgroundStyle,
  ICON_BACKGROUNDS,
  SYMBOL_GROUPS,
  symbolUrl,
} from '../model/icon';

const SWATCH =
  'relative aspect-square cursor-pointer outline-none ring-offset-2 ring-offset-popover focus-visible:ring-2 focus-visible:ring-ring data-checked:ring-2 data-checked:ring-ember data-checked:focus-visible:ring-4 data-checked:focus-visible:ring-ember';

export function IconDesignPanel({
  design,
  onChange,
}: {
  design: GeneratedIcon;
  onChange: (design: GeneratedIcon) => void;
}) {
  const id = useId();

  return (
    <div className="flex flex-col gap-6">
      <section className="flex flex-col gap-2.5">
        <h3 id={`${id}-background`} className="text-xs font-medium">
          {m['app.instances.icon.background_label']()}
        </h3>
        <RadioGroup
          aria-labelledby={`${id}-background`}
          value={design.background}
          onValueChange={(background) =>
            onChange({ ...design, background: background as string })
          }
          className="grid-cols-12 gap-2"
        >
          {ICON_BACKGROUNDS.map((option) => (
            <Radio.Root
              key={option.id}
              value={option.id}
              aria-label={option.label()}
              title={option.label()}
              style={backgroundStyle(option.id)}
              className={`${SWATCH} border border-foreground/15 bg-origin-border`}
            />
          ))}
        </RadioGroup>
      </section>

      <RadioGroup
        aria-label={m['app.instances.icon.symbol_label']()}
        value={design.symbol}
        onValueChange={(symbol) =>
          onChange({ ...design, symbol: symbol as string })
        }
        className="flex flex-col gap-5"
      >
        {SYMBOL_GROUPS.map((group) => (
          <section key={group.id} className="flex flex-col gap-2.5">
            <h3 className="text-xs font-medium">{group.label()}</h3>
            <div className="grid grid-cols-8 gap-2">
              {group.symbols.map((option) => (
                <Radio.Root
                  key={option.id}
                  value={option.id}
                  aria-label={option.label()}
                  title={option.label()}
                  style={
                    option.id === design.symbol
                      ? backgroundStyle(design.background)
                      : undefined
                  }
                  className={`${SWATCH} group/symbol overflow-hidden bg-muted/50 transition-colors hover:bg-muted`}
                >
                  <img
                    src={symbolUrl(option.id)}
                    alt=""
                    className="size-full scale-125 object-cover transition-transform duration-150 ease-out group-hover/symbol:scale-[1.35] motion-reduce:transition-none"
                  />
                </Radio.Root>
              ))}
            </div>
          </section>
        ))}
      </RadioGroup>
    </div>
  );
}
