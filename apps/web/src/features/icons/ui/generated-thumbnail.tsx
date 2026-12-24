import { CubeIcon } from '@phosphor-icons/react';
import type { ComponentProps } from 'react';

import type { GeneratedIcon } from '@/api/instance';
import { Thumbnail } from '@/components/thumbnail';

import { backgroundStyle, symbolUrl } from '../model/icon';

export function GeneratedThumbnail({
  icon,
  ...props
}: Pick<ComponentProps<typeof Thumbnail>, 'size' | 'className'> & {
  icon: Omit<GeneratedIcon, 'kind'>;
}) {
  return (
    <Thumbnail
      icon={CubeIcon}
      src={symbolUrl(icon.symbol)}
      style={backgroundStyle(icon.background)}
      {...props}
    />
  );
}
