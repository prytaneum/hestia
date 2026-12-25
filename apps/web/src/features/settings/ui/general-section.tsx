import { OptionSelect } from '@/components/option-select';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { FieldGroup } from '@/components/ui/field';
import { type Locale, useLocale } from '@/hooks/locale';
import { m } from '@/paraglide/messages.js';
import { locales } from '@/paraglide/runtime.js';

import { DiscordSettings } from './general-discord';

export function GeneralSection() {
  return (
    <FieldGroup>
      <SettingsSection title={m['app.settings.language.legend']()}>
        <SettingList>
          <SettingItem
            htmlFor="settings-language"
            label={m['app.settings.language.label']()}
            description={m['app.settings.language.hint']()}
          >
            <LanguageSelect id="settings-language" />
          </SettingItem>
        </SettingList>
      </SettingsSection>
      <DiscordSettings />
    </FieldGroup>
  );
}

const LANGUAGE_NAMES: Record<Locale, string> = {
  en: 'English',
  'pt-BR': 'Português (Brasil)',
};

const options = locales.map((locale) => ({
  value: locale,
  label: LANGUAGE_NAMES[locale],
}));

function LanguageSelect({ id }: { id: string }) {
  const { locale, changeLocale } = useLocale();

  return (
    <OptionSelect
      id={id}
      options={options}
      value={locale}
      onChange={changeLocale}
    />
  );
}
