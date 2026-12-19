import type { ContentKind } from '@/api/content';
import { Thumbnail } from '@/components/thumbnail';
import { ItemMedia } from '@/components/ui/item';

import { kindIcon } from '../model/kinds';

export function ContentMedia({
  src,
  kind,
}: {
  src: string | null | undefined;
  kind: ContentKind;
}) {
  return (
    <ItemMedia variant="image">
      {src ? (
        <img src={src} alt="" loading="lazy" />
      ) : (
        <Thumbnail icon={kindIcon[kind]} size="full" />
      )}
    </ItemMedia>
  );
}
