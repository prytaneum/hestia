import { CubeIcon } from '@phosphor-icons/react';
import type { ComponentProps } from 'react';

import type { Instance } from '@/api/instance';
import { Thumbnail } from '@/components/thumbnail';
import { GeneratedThumbnail } from '@/features/icons';

import { useIconSource } from '../queries/icons';

type IconProps = Pick<ComponentProps<typeof Thumbnail>, 'size' | 'className'>;

export function InstanceIcon({
  instance,
  ...props
}: IconProps & { instance: Instance }) {
  const src = useIconSource(instance);

  return instance.icon?.kind === 'generated' ? (
    <GeneratedThumbnail icon={instance.icon} {...props} />
  ) : (
    <Thumbnail icon={CubeIcon} src={src} {...props} />
  );
}
