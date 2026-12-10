import { useLocation } from '@tanstack/react-router';
import { useEffect, useRef } from 'react';

export function useCloseOnNavigate(
  open: boolean,
  onOpenChange: (open: boolean) => void,
) {
  const pathname = useLocation({ select: (location) => location.pathname });
  const openedAt = useRef(pathname);
  useEffect(() => {
    if (!open) {
      openedAt.current = pathname;
    } else if (openedAt.current !== pathname) {
      onOpenChange(false);
    }
  }, [open, pathname, onOpenChange]);
}
