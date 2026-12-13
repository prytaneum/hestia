import {
  Field,
  FieldContent,
  FieldDescription,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from '@/components/ui/field';
import { m } from '@/paraglide/messages.js';

import { LanguageSelect } from './language-select';

export function GeneralSection() {
  return (
    <FieldGroup>
      <FieldSet>
        <FieldLegend>{m['app.settings.language.legend']()}</FieldLegend>
        <Field orientation="horizontal">
          <FieldContent>
            <FieldLabel htmlFor="settings-language">
              {m['app.settings.language.label']()}
            </FieldLabel>
            <FieldDescription>
              {m['app.settings.language.hint']()}
            </FieldDescription>
          </FieldContent>
          <LanguageSelect id="settings-language" />
        </Field>
      </FieldSet>
    </FieldGroup>
  );
}
