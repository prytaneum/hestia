import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { FieldGroup } from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import { m } from '@/paraglide/messages.js';

import { useLibraryState } from '../store';

export function LibrarySection() {
  const { launcherArt, showLauncherArt } = useLibraryState();

  return (
    <FieldGroup>
      <SettingsSection title={m['app.library.settings.legend']()}>
        <SettingList>
          <SettingItem
            htmlFor="library-launcher-art"
            label={m['app.library.settings.launcher_art']()}
            description={m['app.library.settings.launcher_art_hint']()}
          >
            <Switch
              id="library-launcher-art"
              checked={launcherArt}
              onCheckedChange={showLauncherArt}
            />
          </SettingItem>
        </SettingList>
      </SettingsSection>
    </FieldGroup>
  );
}
