import { useQueries, useQuery } from '@tanstack/react-query';
import { pluginQueries } from '@/queries/plugin';

export function useInstalledAuthors(): {
  settled: boolean;
  fingerprints: string[];
} {
  const list = useQuery(pluginQueries.list());
  const grants = useQueries({
    queries: (list.data ?? [])
      .filter(
        (plugin) => plugin.kind === 'wasm' && plugin.source === 'repository',
      )
      .map((plugin) => pluginQueries.grant(plugin.id)),
  });
  return {
    settled: list.isSuccess && grants.every((grant) => !grant.isPending),
    fingerprints: grants.flatMap((grant) =>
      grant.data?.signer ? [grant.data.signer.fingerprint] : [],
    ),
  };
}
