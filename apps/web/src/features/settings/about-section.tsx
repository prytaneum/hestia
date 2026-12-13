import { Logo } from '@/components/app-shell/logo';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemGroup,
  ItemMedia,
  ItemTitle,
} from '@/components/ui/item';
import { m } from '@/paraglide/messages.js';

import { useAppVersion } from './queries';

export function AboutSection() {
  const version = useAppVersion().data;

  return (
    <ItemGroup>
      <Item>
        <ItemMedia variant="image">
          <Logo />
        </ItemMedia>
        <ItemContent>
          <ItemTitle>Hestia</ItemTitle>
          <ItemDescription>{m['app.tagline']()}</ItemDescription>
        </ItemContent>
      </Item>
      <Item variant="outline">
        <ItemContent>
          <ItemTitle>{m['app.settings.about.version']()}</ItemTitle>
        </ItemContent>
        <ItemActions className="font-mono">{version ?? '—'}</ItemActions>
      </Item>
      <Item variant="outline">
        <ItemContent>
          <ItemTitle>{m['app.settings.about.license']()}</ItemTitle>
        </ItemContent>
        <ItemActions>GPL-3.0-only</ItemActions>
      </Item>
    </ItemGroup>
  );
}
