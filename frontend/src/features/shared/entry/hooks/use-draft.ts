import { useState } from 'react';

export function useDraft<T>(
  value: T,
  signature: string,
): [T, (next: T) => void] {
  const [draft, setDraft] = useState(value);
  const [seededFrom, setSeededFrom] = useState(signature);

  if (seededFrom !== signature) {
    setSeededFrom(signature);
    setDraft(value);
  }

  return [draft, setDraft];
}
