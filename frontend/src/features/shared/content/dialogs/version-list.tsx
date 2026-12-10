import type { ContentVersion } from '@/api';
import { OfflineState } from '@/components/layout/offline-state';
import { CardGridSkeleton } from '@/components/layout/skeleton';
import { Badge } from '@/components/ui/badge';
import { agoLabel } from '@/lib/format';
import { cn } from '@/lib/utils';
import { m } from '@/paraglide/messages.js';
import { useOffline } from '@/queries/net';

export function VersionList({
  versions,
  pending,
  notice,
  selectedId,
  isCurrent,
  onSelect,
}: {
  versions: ContentVersion[];
  pending: boolean;
  notice?: string;
  selectedId: string | undefined;
  isCurrent: (version: ContentVersion) => boolean;
  onSelect: (id: string) => void;
}) {
  const offline = useOffline();

  const body = () => {
    if (offline && versions.length === 0) return <OfflineState />;
    if (notice) return <Message>{notice}</Message>;
    if (pending) {
      return (
        <CardGridSkeleton grid="divide-y divide-border" count={4} card="h-14" />
      );
    }
    if (versions.length === 0) {
      return <Message>{m['entry.create.no_versions_match']()}</Message>;
    }
    return versions.map((version) => (
      <VersionOption
        key={version.id}
        version={version}
        selected={selectedId === version.id}
        current={isCurrent(version)}
        onSelect={() => onSelect(version.id)}
      />
    ));
  };

  return (
    <div className="max-h-64 divide-y divide-border overflow-y-auto border border-border">
      {body()}
    </div>
  );
}

function Message({ children }: { children: string }) {
  return (
    <p className="px-3 py-6 text-center text-xs text-muted-foreground">
      {children}
    </p>
  );
}

function VersionOption({
  version,
  selected,
  current,
  onSelect,
}: {
  version: ContentVersion;
  selected: boolean;
  current: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      aria-pressed={selected}
      onClick={onSelect}
      className={cn(
        'flex w-full items-center gap-2.5 px-3 py-2 text-left outline-none transition-colors focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-inset',
        selected ? 'bg-muted text-foreground' : 'hover:bg-muted/50',
      )}
    >
      <span
        className={cn(
          'size-1.5 shrink-0 rounded-full',
          selected ? 'bg-ember' : 'bg-transparent',
        )}
      />
      <span className="min-w-0 flex-1">
        <span className="block truncate font-mono text-xs">
          {version.versionNumber}
        </span>
        <span className="block truncate text-[11px] text-muted-foreground">
          {version.gameVersions.join(', ')} ·{' '}
          {agoLabel(Date.parse(version.datePublished) / 1000)}
        </span>
      </span>
      {version.channel !== 'release' && (
        <Badge variant="outline" className="shrink-0 text-[10px]">
          {version.channel}
        </Badge>
      )}
      {current && (
        <Badge variant="secondary" className="shrink-0 text-[10px]">
          {m['content.current_version']()}
        </Badge>
      )}
    </button>
  );
}
