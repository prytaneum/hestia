import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { type Locale, useLocale } from '@/hooks/locale';
import { locales } from '@/paraglide/runtime.js';

const LANGUAGE_NAMES: Record<Locale, string> = {
  en: 'English',
  'pt-BR': 'Português (Brasil)',
};

const items = locales.map((locale) => ({
  value: locale,
  label: LANGUAGE_NAMES[locale],
}));

export function LanguageSelect({ id }: { id: string }) {
  const { locale, changeLocale } = useLocale();

  return (
    <Select
      items={items}
      value={locale}
      onValueChange={(value) => {
        if (value) changeLocale(value);
      }}
    >
      <SelectTrigger id={id} className="w-48">
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {items.map((item) => (
            <SelectItem key={item.value} value={item.value}>
              {item.label}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}
