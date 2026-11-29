import { useState } from 'react';

export function useOnOpen(open: boolean, reset: () => void) {
  const [wasOpen, setWasOpen] = useState(open);

  if (wasOpen !== open) {
    setWasOpen(open);
    if (open) reset();
  }
}
