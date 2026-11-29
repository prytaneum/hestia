import { CheckIcon } from '@phosphor-icons/react';

import type { Cape, Skin, SkinVariant } from '@/api';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import {
  SkinModel,
  skinDisplayName,
  skinVariantLabel,
} from '@/features/skins/components';
import { m } from '@/paraglide/messages.js';

export function PreviewPanel({
  skin,
  cape,
  previewing,
  onApply,
  onVariantChange,
}: {
  skin: Skin;
  cape?: Cape;
  previewing: boolean;
  onApply: () => void;
  onVariantChange?: (variant: SkinVariant) => void;
}) {
  return (
    <div className="sticky top-5 w-64 shrink-0">
      <div className="relative border border-border bg-muted/40">
        {previewing && (
          <Badge
            variant="secondary"
            className="absolute top-2 left-2 z-10 bg-background/80 backdrop-blur-xs"
          >
            {m['skin.previewing']()}
          </Badge>
        )}
        <SkinModel
          texture={skin.texture}
          capeTexture={cape?.texture}
          variant={skin.variant}
          width={254}
          height={330}
        />
      </div>

      <div className="border border-t-0 border-border p-3">
        <div className="truncate text-sm font-medium">
          {skinDisplayName(skin)}
        </div>
        <div className="mt-1.5 flex items-center gap-1.5">
          {onVariantChange ? (
            <ToggleGroup
              variant="outline"
              size="sm"
              value={[skin.variant]}
              onValueChange={(vals: string[]) => {
                const next = vals[vals.length - 1];
                if (next && next !== skin.variant)
                  onVariantChange(next as SkinVariant);
              }}
            >
              <ToggleGroupItem value="classic">
                {m['skin.wide']()}
              </ToggleGroupItem>
              <ToggleGroupItem value="slim">{m['skin.slim']()}</ToggleGroupItem>
            </ToggleGroup>
          ) : (
            <Badge variant="secondary">{skinVariantLabel(skin)}</Badge>
          )}
          <Badge variant="outline">
            {cape ? cape.name : m['skin.no_cape']()}
          </Badge>
        </div>

        <div className="mt-3 flex gap-1.5">
          {previewing ? (
            <Button
              size="sm"
              data-icon="inline-start"
              className="flex-1 bg-ember text-ember-foreground hover:bg-ember/90"
              onClick={onApply}
            >
              <CheckIcon weight="bold" />
              {m['app.action.apply']()}
            </Button>
          ) : (
            <p className="text-xs text-muted-foreground">
              {m['skin.equipped_hint']()}
            </p>
          )}
        </div>
      </div>
    </div>
  );
}
