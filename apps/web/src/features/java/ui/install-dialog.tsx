import { CheckIcon, DownloadSimpleIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import type { InstallStatus, Release, Runtime } from '@/api/java';
import { QueryState } from '@/components/query-state';
import { RadioCard } from '@/components/radio-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from '@/components/ui/dialog';
import { FieldDescription, FieldLegend, FieldSet } from '@/components/ui/field';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemGroup,
  ItemTitle,
} from '@/components/ui/item';
import { RadioGroup } from '@/components/ui/radio-group';
import { Skeleton } from '@/components/ui/skeleton';
import { m } from '@/paraglide/messages.js';

import { majorLabel, vendorLabel } from '../model/labels';
import { useJavaCatalog } from '../queries/catalog';
import { useInstallJava } from '../queries/installs';
import type { Installs } from '../queries/options';
import { InstallFooter } from './install-footer';

const DEFAULT_MAJOR = 21;

export function InstallDialog({
  runtimes,
  installs,
}: {
  runtimes: Runtime[];
  installs: Installs;
}) {
  const installedMajors = new Set(runtimes.map((runtime) => runtime.major));
  const [picked, setPicked] = useState<number | null>(null);
  const fallback =
    MAJORS.find((value) => !installedMajors.has(value)) ?? DEFAULT_MAJOR;
  const major = picked ?? fallback;

  return (
    <Dialog onOpenChange={(open) => setPicked(open ? fallback : null)}>
      <DialogTrigger render={<Button variant="default" size="sm" />}>
        <DownloadSimpleIcon data-icon="inline-start" />
        {m['app.settings.java.install']()}
      </DialogTrigger>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{m['app.settings.java.install']()}</DialogTitle>
          <DialogDescription>
            {m['app.settings.java.install_description']()}
          </DialogDescription>
        </DialogHeader>
        <FieldSet>
          <FieldLegend variant="label">
            {m['app.settings.java.version_label']()}
          </FieldLegend>
          <MajorPicker
            value={major}
            installed={installedMajors}
            onChange={setPicked}
          />
        </FieldSet>
        <FieldSet>
          <FieldLegend variant="label">
            {m['app.settings.java.builds_label']()}
          </FieldLegend>
          <Releases
            major={major}
            installed={new Set(runtimes.map((runtime) => runtime.id))}
            installs={installs}
          />
        </FieldSet>
        <DialogFooter>
          <DialogClose render={<Button variant="outline" />}>
            {m['app.settings.java.done']()}
          </DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function Releases({
  major,
  installed,
  installs,
}: {
  major: number;
  installed: Set<string>;
  installs: Installs;
}) {
  return (
    <QueryState
      query={useJavaCatalog(major)}
      pending={
        <div className="flex flex-col gap-2">
          <Skeleton className="h-10" />
          <Skeleton className="h-10" />
        </div>
      }
      empty={
        <FieldDescription>
          {m['app.settings.java.no_releases']({ major: String(major) })}
        </FieldDescription>
      }
    >
      {(releases) => (
        <ItemGroup className="max-h-64 gap-2 overflow-y-auto">
          {releases.map((release, index) => (
            <ReleaseItem
              key={release.id}
              release={release}
              recommended={index === 0}
              installed={installed.has(release.id)}
              status={installs[release.id]}
            />
          ))}
        </ItemGroup>
      )}
    </QueryState>
  );
}

const MAJORS = [25, 21, 17, 8];

function MajorPicker({
  value,
  installed,
  onChange,
}: {
  value: number;
  installed: Set<number>;
  onChange: (major: number) => void;
}) {
  return (
    <RadioGroup
      value={value}
      onValueChange={(next) => onChange(next as number)}
      className="grid-cols-2 sm:grid-cols-4"
    >
      {MAJORS.map((major) => (
        <RadioCard
          key={major}
          id={`java-major-${major}`}
          value={major}
          title={
            <>
              {majorLabel(major)}
              {installed.has(major) && (
                <CheckIcon className="size-3 text-muted-foreground" />
              )}
            </>
          }
        />
      ))}
    </RadioGroup>
  );
}

function ReleaseItem({
  release,
  recommended,
  installed,
  status,
}: {
  release: Release;
  recommended: boolean;
  installed: boolean;
  status?: InstallStatus;
}) {
  const install = useInstallJava();
  const busy = status?.state === 'running' || install.isPending;

  return (
    <Item variant="outline" size="sm" role="listitem">
      <ItemContent className="min-w-0">
        <ItemTitle>
          {vendorLabel[release.vendor]()}
          <span className="font-mono font-normal text-muted-foreground">
            {release.version}
          </span>
          {recommended && (
            <Badge variant="secondary">
              {m['app.settings.java.recommended']()}
            </Badge>
          )}
        </ItemTitle>
      </ItemContent>
      <ItemActions>
        {installed ? (
          <span className="flex items-center gap-1 text-muted-foreground">
            <CheckIcon className="size-3.5" />
            {m['app.settings.java.installed']()}
          </span>
        ) : (
          status?.state !== 'running' && (
            <Button
              variant={recommended ? 'default' : 'outline'}
              size="sm"
              disabled={busy}
              onClick={() => install.mutate(release.id)}
            >
              <DownloadSimpleIcon data-icon="inline-start" />
              {m['app.settings.java.install_action']()}
            </Button>
          )
        )}
      </ItemActions>
      <InstallFooter
        id={release.id}
        status={status}
        label={m['app.settings.java.installing']()}
        onRetry={() => install.mutate(release.id)}
      />
    </Item>
  );
}
