import { CoffeeIcon, FolderSimplePlusIcon } from '@phosphor-icons/react';
import { open } from '@tauri-apps/plugin-dialog';

import { Button } from '@/components/ui/button';
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@/components/ui/empty';
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSeparator,
  FieldSet,
} from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { errorMessage } from '@/lib/errors';
import { m } from '@/paraglide/messages.js';

import { DetectedSection } from './detected-section';
import { InstallDialog } from './install-dialog';
import { useAddCustomJava, useJavaInstalls, useJavaRuntimes } from './queries';
import { RuntimeList } from './runtime-list';
import { VendorSelect } from './vendor-select';

export function JavaSection() {
  const runtimes = useJavaRuntimes();
  const installs = useJavaInstalls();
  const addCustom = useAddCustomJava();

  const list = runtimes.data ?? [];
  const empty = list.length === 0 && Object.keys(installs).length === 0;

  const pickFolder = async () => {
    const path = await open({
      directory: true,
      title: m['app.settings.java.custom_picker_title'](),
    });
    if (typeof path === 'string') addCustom.mutate(path);
  };

  const addFolder = (
    <Button
      variant="outline"
      size="sm"
      disabled={addCustom.isPending}
      onClick={pickFolder}
    >
      <FolderSimplePlusIcon data-icon="inline-start" />
      {m['app.settings.java.add_custom']()}
    </Button>
  );

  return (
    <FieldGroup>
      <FieldSet>
        <FieldLegend>{m['app.settings.java.legend']()}</FieldLegend>
        <div className="flex items-start justify-between gap-4">
          <FieldDescription>
            {m['app.settings.java.description']()}
          </FieldDescription>
          {!empty && (
            <div className="flex shrink-0 gap-2">
              {addFolder}
              <InstallDialog runtimes={list} installs={installs} />
            </div>
          )}
        </div>
        {runtimes.isPending ? (
          <Skeleton className="h-14" />
        ) : runtimes.isError ? (
          <FieldError>{errorMessage(runtimes.error)}</FieldError>
        ) : empty ? (
          <Empty className="border">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <CoffeeIcon />
              </EmptyMedia>
              <EmptyTitle>{m['app.settings.java.empty_title']()}</EmptyTitle>
              <EmptyDescription>
                {m['app.settings.java.empty_description']()}
              </EmptyDescription>
            </EmptyHeader>
            <EmptyContent className="flex-row justify-center">
              {addFolder}
              <InstallDialog runtimes={list} installs={installs} />
            </EmptyContent>
          </Empty>
        ) : (
          <RuntimeList runtimes={list} installs={installs} />
        )}
        {addCustom.isError && (
          <FieldError>{errorMessage(addCustom.error)}</FieldError>
        )}
      </FieldSet>
      <FieldSeparator />
      <DetectedSection />
      <FieldSeparator />
      <FieldSet>
        <FieldLegend>{m['app.settings.java.vendor_legend']()}</FieldLegend>
        <Field orientation="horizontal">
          <FieldContent>
            <FieldLabel htmlFor="java-vendor">
              {m['app.settings.java.vendor_label']()}
            </FieldLabel>
            <FieldDescription>
              {m['app.settings.java.vendor_hint']()}
            </FieldDescription>
          </FieldContent>
          <VendorSelect id="java-vendor" />
        </Field>
      </FieldSet>
    </FieldGroup>
  );
}
