import { useState } from 'react';

import { ErrorText } from '@/components/error-text';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { m } from '@/paraglide/messages.js';

import { useCurseForgeKey, useSetCurseForgeKey } from '../queries/providers';

export function CurseForgeSection() {
  const status = useCurseForgeKey().data;
  const save = useSetCurseForgeKey();
  const [key, setKey] = useState('');

  let hint = m['app.content.settings.key_hint_none']();
  if (status?.custom) hint = m['app.content.settings.key_hint_custom']();
  else if (status?.builtIn) hint = m['app.content.settings.key_hint_builtin']();

  return (
    <FieldGroup>
      <SettingsSection
        title={m['app.content.settings.legend']()}
        description={m['app.content.settings.description']()}
      >
        <SettingList>
          <SettingItem
            htmlFor="curseforge-key"
            label={m['app.content.settings.key_label']()}
            description={hint}
          >
            <form
              className="flex items-center gap-2"
              onSubmit={(event) => {
                event.preventDefault();
                save.mutate(key.trim(), { onSuccess: () => setKey('') });
              }}
            >
              <Input
                id="curseforge-key"
                type="password"
                autoComplete="off"
                className="w-56 font-mono"
                placeholder={m['app.content.settings.key_placeholder']()}
                value={key}
                onChange={(event) => setKey(event.target.value)}
              />
              <Button
                type="submit"
                size="sm"
                disabled={!key.trim() || save.isPending}
              >
                {m['app.action.save']()}
              </Button>
              {status?.custom && (
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={save.isPending}
                  onClick={() => save.mutate(null)}
                >
                  {m['app.content.settings.clear']()}
                </Button>
              )}
            </form>
          </SettingItem>
        </SettingList>
        <ErrorText error={save.error} />
      </SettingsSection>
    </FieldGroup>
  );
}
