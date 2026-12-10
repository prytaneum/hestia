import { type Dispatch, useEffect } from 'react';

import { errorMessage } from '@/api';
import { inspectFiles } from '../lib';
import type { WizardAction } from './use-wizard';

export function useInitialFiles(
  open: boolean,
  initialFiles: string[] | undefined,
  dispatch: Dispatch<WizardAction>,
) {
  useEffect(() => {
    if (!open || !initialFiles?.length) return;
    let cancelled = false;
    inspectFiles(initialFiles)
      .then((inspected) => {
        if (!cancelled) dispatch({ type: 'addFiles', files: inspected });
      })
      .catch((error: unknown) => {
        if (cancelled) return;
        dispatch({ type: 'installError', message: errorMessage(error) });
      });
    return () => {
      cancelled = true;
    };
  }, [open, initialFiles, dispatch]);
}
