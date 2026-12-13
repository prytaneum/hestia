import { DownloadSimpleIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import type { Runtime } from '@/api/java';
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
import {
  FieldDescription,
  FieldError,
  FieldLegend,
  FieldSet,
} from '@/components/ui/field';
import { ItemGroup } from '@/components/ui/item';
import { Skeleton } from '@/components/ui/skeleton';
import { errorMessage } from '@/lib/errors';
import { m } from '@/paraglide/messages.js';

import { MAJORS, MajorPicker } from './major-picker';
import { type Installs, useJavaCatalog } from './queries';
import { ReleaseItem } from './release-item';

const DEFAULT_MAJOR = 21;

export function InstallDialog({
  runtimes,
  installs,
  variant = 'default',
}: {
  runtimes: Runtime[];
  installs: Installs;
  variant?: 'default' | 'outline';
}) {
  const installedMajors = new Set(runtimes.map((runtime) => runtime.major));
  const [picked, setPicked] = useState<number | null>(null);
  const fallback =
    MAJORS.find((value) => !installedMajors.has(value)) ?? DEFAULT_MAJOR;
  const major = picked ?? fallback;

  return (
    <Dialog onOpenChange={(open) => setPicked(open ? fallback : null)}>
      <DialogTrigger render={<Button variant={variant} size="sm" />}>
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
  const catalog = useJavaCatalog(major);

  if (catalog.isPending) {
    return (
      <div className="flex flex-col gap-2">
        <Skeleton className="h-10" />
        <Skeleton className="h-10" />
      </div>
    );
  }
  if (catalog.isError) {
    return <FieldError>{errorMessage(catalog.error)}</FieldError>;
  }
  if (catalog.data.length === 0) {
    return (
      <FieldDescription>
        {m['app.settings.java.no_releases']({ major: String(major) })}
      </FieldDescription>
    );
  }

  return (
    <ItemGroup className="max-h-64 gap-2 overflow-y-auto">
      {catalog.data.map((release, index) => (
        <ReleaseItem
          key={release.id}
          release={release}
          recommended={index === 0}
          installed={installed.has(release.id)}
          status={installs[release.id]}
        />
      ))}
    </ItemGroup>
  );
}
