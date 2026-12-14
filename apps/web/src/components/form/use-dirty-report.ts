import { type AnyFormApi, useSelector } from '@tanstack/react-form';
import { useEffect } from 'react';

export function useDirtyReport(
  form: AnyFormApi,
  onDirtyChange?: (dirty: boolean) => void,
) {
  const dirty = useSelector(form.store, (state) => !state.isDefaultValue);

  useEffect(() => {
    onDirtyChange?.(dirty);
  }, [dirty, onDirtyChange]);

  useEffect(() => () => onDirtyChange?.(false), [onDirtyChange]);
}
