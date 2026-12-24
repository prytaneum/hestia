import { HardDrivesIcon } from '@phosphor-icons/react';
import type { ComponentProps } from 'react';

import type { Server } from '@/api/server';
import { Thumbnail } from '@/components/thumbnail';
import { GeneratedThumbnail } from '@/features/icons';

import { useIconImage } from '../queries/servers';
import { SoftwareIcon } from './software-icon';

type IconProps = Pick<ComponentProps<typeof Thumbnail>, 'size' | 'className'>;

export function ServerIcon({
  server,
  ...props
}: IconProps & { server: Server }) {
  const image = useIconImage(server);
  const { icon, software } = server;

  if (!icon) return <SoftwareIcon software={software} {...props} />;
  if (icon.kind === 'generated') {
    return <GeneratedThumbnail icon={icon} {...props} />;
  }
  return <Thumbnail icon={HardDrivesIcon} src={image} {...props} />;
}
