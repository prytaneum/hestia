import type { Screenshot } from '@/api/instance';
import { createTargetDialog, useTargetDialog } from '@/lib/target-dialog';

export const removeStore = createTargetDialog<Screenshot>();

export const useRemoveDialog = () => useTargetDialog(removeStore);
