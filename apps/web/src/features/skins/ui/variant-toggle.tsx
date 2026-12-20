import { SKIN_VARIANTS, type SkinVariant } from '@/api/skins';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';

import { variantLabel } from '../model/labels';

export function VariantToggle({
  value,
  onChange,
  className,
}: {
  value: SkinVariant;
  onChange: (variant: SkinVariant) => void;
  className?: string;
}) {
  return (
    <ToggleGroup
      variant="outline"
      size="sm"
      spacing={0}
      className={className}
      value={[value]}
      onValueChange={([next]) => {
        if (next) onChange(next as SkinVariant);
      }}
    >
      {SKIN_VARIANTS.map((variant) => (
        <ToggleGroupItem key={variant} value={variant} className="flex-1">
          {variantLabel[variant]()}
        </ToggleGroupItem>
      ))}
    </ToggleGroup>
  );
}
