import { PackageIcon } from '@phosphor-icons/react';
import { Link } from '@tanstack/react-router';
import type { PluginRevoked, RepositoryFailure } from '@/api';
import { Notice } from '@/components/display/warning-notice';
import { Empty } from '@/components/layout/empty';
import { buttonVariants } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';
import { usePluginNamer } from '@/queries/plugin';

/** What fetching the repositories turned up beside what was asked for. */
export function RepositoryNotices({
  revoked = [],
  failed = [],
  failedMessage,
}: {
  revoked?: PluginRevoked[];
  failed?: RepositoryFailure[];
  failedMessage: (params: { repository: string }) => string;
}) {
  const nameOf = usePluginNamer();
  return (
    <>
      {revoked.map((entry) => (
        <Notice
          key={`${entry.repository}:${entry.id}:${entry.version}`}
          message={m['plugin.manager.revoked']({
            name: nameOf(entry.id),
            version: entry.version,
            repository: entry.repository,
          })}
          hint={entry.reason}
        />
      ))}
      {failed.map(({ repository, detail }) => (
        <Notice
          key={repository}
          message={failedMessage({ repository })}
          hint={detail}
        />
      ))}
    </>
  );
}

export function NoRepositories({ children }: { children: string }) {
  return (
    <Empty
      className="flex-1"
      icon={PackageIcon}
      action={
        <Link
          to="/plugins/repositories"
          className={buttonVariants({ variant: 'outline', size: 'sm' })}
        >
          {m['plugin.manager.repositories.add.action']()}
        </Link>
      }
    >
      {children}
    </Empty>
  );
}
