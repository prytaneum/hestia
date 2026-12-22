import { HardDrivesIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import type { ComponentProps } from 'react';

import { Thumbnail } from '@/components/thumbnail';
import { backgroundStyle } from '@/features/instances';
import { useRegistry } from '@/lib/registry';

import { type SoftwareVisual, softwareVisuals } from '../registry';

const FALLBACK = { background: 'gray', icon: HardDrivesIcon };

type IconProps = Pick<ComponentProps<typeof Thumbnail>, 'size' | 'className'>;

export function useSoftwareVisual(
  software: string,
): SoftwareVisual | undefined {
  return useRegistry(softwareVisuals).find(({ id }) => id === software);
}

export function SoftwareIcon({
  software,
  className,
  ...props
}: IconProps & { software: string }) {
  const visual = useSoftwareVisual(software) ?? FALLBACK;

  return (
    <Thumbnail
      icon={visual.icon ?? HardDrivesIcon}
      weight="fill"
      src={'symbol' in visual ? visual.symbol : undefined}
      style={backgroundStyle(visual.background)}
      className={cn('text-icon-foreground', className)}
      {...props}
    />
  );
}
