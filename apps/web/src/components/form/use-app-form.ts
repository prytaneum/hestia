import { createFormHook } from '@tanstack/react-form';

import { fieldContext, formContext } from './context';
import { SaveActions } from './save-actions';
import { TextField } from './text-field';

export const { useAppForm } = createFormHook({
  fieldContext,
  formContext,
  fieldComponents: { TextField },
  formComponents: { SaveActions },
});
