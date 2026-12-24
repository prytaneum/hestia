import { Radio } from '@base-ui/react/radio';
import type { Icon } from '@phosphor-icons/react';

export function PickerTile({
  value,
  label,
  src,
  icon: Glyph,
}: {
  value: string;
  label: string;
  src?: string;
  icon: Icon;
}) {
  return (
    <Radio.Root
      value={value}
      className="group/tile flex h-28 cursor-pointer flex-col items-center justify-center gap-1 bg-muted/50 text-xs font-medium text-muted-foreground ring-offset-2 ring-offset-popover transition-colors outline-none hover:bg-muted hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring data-checked:bg-ember/10 data-checked:text-foreground data-checked:ring-2 data-checked:ring-ember data-checked:focus-visible:ring-4 data-checked:focus-visible:ring-ember"
    >
      {src ? (
        <img
          src={src}
          alt=""
          className="size-14 scale-125 object-contain transition-transform duration-150 ease-out group-hover/tile:scale-[1.35] motion-reduce:transition-none"
        />
      ) : (
        <Glyph
          weight="fill"
          className="size-14 p-2 transition-transform duration-150 ease-out group-hover/tile:scale-110 motion-reduce:transition-none"
        />
      )}
      {label}
    </Radio.Root>
  );
}
