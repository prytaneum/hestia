import { Logo } from '@/components/logo';
import { SettingItem, SettingList } from '@/components/setting-item';
import {
  Item,
  ItemContent,
  ItemDescription,
  ItemMedia,
  ItemTitle,
} from '@/components/ui/item';
import { m } from '@/paraglide/messages.js';

import { useAppVersion } from '../queries/app-version';

export function AboutSection() {
  const version = useAppVersion().data;

  return (
    <div className="flex flex-col gap-4">
      <Item>
        <ItemMedia variant="image">
          <Logo />
        </ItemMedia>
        <ItemContent>
          <ItemTitle>Hestia</ItemTitle>
          <ItemDescription>{m['app.tagline']()}</ItemDescription>
        </ItemContent>
      </Item>
      <SettingList>
        <SettingItem label={m['app.settings.about.version']()}>
          <span className="font-mono">{version ?? '—'}</span>
        </SettingItem>
        <SettingItem label={m['app.settings.about.license']()}>
          GPL-3.0-only
        </SettingItem>
      </SettingList>
      <p className="text-xs text-muted-foreground">
        {m['app.settings.about.disclaimer']()}
      </p>
    </div>
  );
}
