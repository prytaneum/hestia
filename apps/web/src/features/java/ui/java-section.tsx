import { CoffeeIcon, FolderSimplePlusIcon } from '@phosphor-icons/react';

import { VENDORS } from '@/api/java';
import { dialogApi } from '@/api/native/dialog';
import { EmptyState } from '@/components/empty-state';
import { ErrorText } from '@/components/error-text';
import { OptionSelect } from '@/components/option-select';
import { QueryState } from '@/components/query-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Button } from '@/components/ui/button';
import { FieldGroup, FieldSeparator } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { m } from '@/paraglide/messages.js';

import { vendorLabel } from '../model/labels';
import { useJavaVendor, useSetJavaVendor } from '../queries/catalog';
import { useJavaInstalls } from '../queries/installs';
import { useAddCustomJava, useJavaRuntimes } from '../queries/runtimes';
import { DetectedSection } from './detected-section';
import { InstallDialog } from './install-dialog';
import { RuntimeList } from './runtime-list';

export function JavaSection() {
  const runtimes = useJavaRuntimes();
  const installs = useJavaInstalls();
  const addCustom = useAddCustomJava();

  const list = runtimes.data ?? [];
  const empty = list.length === 0 && Object.keys(installs).length === 0;

  const pickFolder = async () => {
    const path = await dialogApi.pickFolder(
      m['app.settings.java.custom_picker_title'](),
    );
    if (path) addCustom.mutate(path);
  };

  const actions = (
    <>
      <Button
        variant="outline"
        size="sm"
        disabled={addCustom.isPending}
        onClick={pickFolder}
      >
        <FolderSimplePlusIcon data-icon="inline-start" />
        {m['app.settings.java.add_custom']()}
      </Button>
      <InstallDialog runtimes={list} installs={installs} />
    </>
  );

  return (
    <FieldGroup>
      <SettingsSection
        title={m['app.settings.java.legend']()}
        description={m['app.settings.java.description']()}
        actions={!empty && actions}
      >
        <QueryState
          query={runtimes}
          pending={<Skeleton className="h-14" />}
          isEmpty={() => empty}
          empty={
            <EmptyState
              className="border"
              icon={<CoffeeIcon />}
              title={m['app.settings.java.empty_title']()}
              description={m['app.settings.java.empty_description']()}
              action={actions}
            />
          }
        >
          {(data) => <RuntimeList runtimes={data} installs={installs} />}
        </QueryState>
        <ErrorText error={addCustom.error} />
      </SettingsSection>
      <FieldSeparator />
      <DetectedSection />
      <FieldSeparator />
      <SettingsSection title={m['app.settings.java.vendor_legend']()}>
        <SettingList>
          <SettingItem
            htmlFor="java-vendor"
            label={m['app.settings.java.vendor_label']()}
            description={m['app.settings.java.vendor_hint']()}
          >
            <VendorSelect id="java-vendor" />
          </SettingItem>
        </SettingList>
      </SettingsSection>
    </FieldGroup>
  );
}

function VendorSelect({ id }: { id: string }) {
  const vendor = useJavaVendor().data;
  const setVendor = useSetJavaVendor();

  return (
    <OptionSelect
      id={id}
      options={VENDORS.map((value) => ({ value, label: vendorLabel[value]() }))}
      value={vendor ?? null}
      disabled={vendor === undefined || setVendor.isPending}
      onChange={(value) => setVendor.mutate(value)}
    />
  );
}
