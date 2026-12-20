import { Toaster as Sonner, type ToasterProps } from 'sonner';
import {
  CheckCircleIcon,
  InfoIcon,
  WarningIcon,
  XCircleIcon,
} from '@phosphor-icons/react';

import { buttonVariants } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';

const Toaster = ({ ...props }: ToasterProps) => {
  return (
    <Sonner
      className="toaster group"
      icons={{
        success: <CheckCircleIcon className="size-4" />,
        info: <InfoIcon className="size-4 text-muted-foreground" />,
        warning: <WarningIcon className="size-4 text-warning" />,
        error: <XCircleIcon className="size-4 text-destructive" />,
        loading: <Spinner />,
      }}
      toastOptions={{
        unstyled: true,
        classNames: {
          toast:
            'cn-toast flex w-(--width) items-start gap-2.5 rounded-none bg-popover p-3 text-xs text-popover-foreground shadow-md ring-1 ring-foreground/10',
          icon: 'flex h-4 shrink-0 items-center',
          content: 'flex min-w-0 flex-1 flex-col gap-0.5',
          title: 'font-medium',
          description: 'text-muted-foreground',
          actionButton: buttonVariants({
            variant: 'outline',
            size: 'xs',
            className: 'shrink-0 self-center',
          }),
          cancelButton: buttonVariants({
            variant: 'ghost',
            size: 'xs',
            className: 'shrink-0 self-center',
          }),
        },
      }}
      {...props}
    />
  );
};

export { Toaster };
