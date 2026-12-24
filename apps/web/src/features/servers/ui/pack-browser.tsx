import { BrowseDialog } from '@/features/content';

import type { PackPicker } from '../queries/pack-picker';

export function PackBrowser({
  picker,
  action,
}: {
  picker: PackPicker;
  action: string;
}) {
  return (
    <BrowseDialog
      kinds={['modpack']}
      section={picker.isBrowsing ? 'modpack' : null}
      onSectionChange={() => undefined}
      onClose={() => picker.setBrowsing(false)}
      host={null}
      catalog={picker.catalog}
      environment="server"
      packAction={action}
      installingPack={picker.choosing}
      onInstallPack={picker.choose}
    />
  );
}
