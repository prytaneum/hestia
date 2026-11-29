import type { Icon } from '@phosphor-icons/react';
import type { ReactNode } from 'react';

import {
  Dialog,
  DialogBody,
  DialogContent,
  type DialogContentVariants,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';

export function AppDialog({
  open,
  onOpenChange,
  size = 'md',
  height,
  icon: TitleIcon,
  title,
  description,
  showCloseButton,
  className,
  children,
}: {
  open: boolean;
  onOpenChange?: (open: boolean) => void;
  icon?: Icon;
  title?: ReactNode;
  description?: ReactNode;
  showCloseButton?: boolean;
  className?: string;
  children: ReactNode;
} & DialogContentVariants) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        size={size}
        height={height}
        showCloseButton={showCloseButton}
        className={className}
      >
        {title && (
          <DialogHeader>
            <DialogTitle className="flex items-center gap-2">
              {TitleIcon && (
                <TitleIcon className="size-4.5 shrink-0 text-muted-foreground" />
              )}
              {title}
            </DialogTitle>
            {description && (
              <DialogDescription>{description}</DialogDescription>
            )}
          </DialogHeader>
        )}
        {children}
      </DialogContent>
    </Dialog>
  );
}

export { DialogBody, DialogFooter };
