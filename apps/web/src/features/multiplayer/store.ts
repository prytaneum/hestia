import type { SavedServer } from '@/api/multiplayer';
import { createTargetDialog, useTargetDialog } from '@/lib/target-dialog';

export const editStore = createTargetDialog<SavedServer | null>();

export const useEditDialog = () => useTargetDialog(editStore);

export const removeStore = createTargetDialog<SavedServer>();

export const useRemoveDialog = () => useTargetDialog(removeStore);
