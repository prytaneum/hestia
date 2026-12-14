import { useCallback, useEffect, useState } from 'react';

const COPIED_MS = 1500;

export function useCopy() {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), COPIED_MS);
    return () => clearTimeout(timer);
  }, [copied]);

  const copy = useCallback(
    (text: string) =>
      navigator.clipboard.writeText(text).then(() => setCopied(true)),
    [],
  );

  return { copied, copy };
}
