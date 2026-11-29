import { createFormHook } from '@tanstack/react-form';
import { fieldContext, formContext } from '@/components/form/context';
import {
  CheckboxField,
  NumberField,
  SelectField,
  SliderField,
  TextField,
} from '@/components/form/fields';
import { SubmitButton } from '@/components/form/submit-button';

export const { useAppForm, withForm } = createFormHook({
  fieldComponents: {
    TextField,
    NumberField,
    SliderField,
    SelectField,
    CheckboxField,
  },
  formComponents: {
    SubmitButton,
  },
  fieldContext,
  formContext,
});
