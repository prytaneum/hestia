import type { Inspection } from '@/api';
import { Notice } from '@/components/display/warning-notice';
import { Badge } from '@/components/ui/badge';
import { m } from '@/paraglide/messages.js';
import { Fingerprint } from '../components';
import { isFirstFromAuthor } from './rows';
import { useInstalledAuthors } from './use-authors';

export function ReviewSigner({
  inspection,
  listingName,
}: {
  inspection: Inspection;
  listingName?: string;
}) {
  const authors = useInstalledAuthors();
  const { signer } = inspection;
  const name = inspection.name || inspection.id;
  const differs = !!listingName && listingName !== name;

  return (
    <div className="space-y-2">
      {signer ? (
        <div className="space-y-1.5 border border-border px-3 py-2.5 text-xs">
          <div className="flex flex-wrap items-center gap-2">
            <span className="text-muted-foreground">
              {m['plugin.manager.review.signer.repository']()}
            </span>
            <code className="break-all">{signer.repository}</code>
            <Badge variant={signer.official ? 'secondary' : 'outline'}>
              {signer.official
                ? m['plugin.manager.review.signer.official']()
                : m['plugin.manager.review.signer.author']()}
            </Badge>
          </div>
          <div className="flex min-w-0 flex-wrap items-center gap-1.5">
            <span className="text-muted-foreground">
              {m['plugin.manager.review.signer.key']()}
            </span>
            <Fingerprint value={signer.fingerprint} />
          </div>
        </div>
      ) : (
        <Notice
          message={m['plugin.manager.review.unsigned.message']()}
          hint={m['plugin.manager.review.unsigned.hint']()}
        />
      )}
      {authors.settled && isFirstFromAuthor(signer, authors.fingerprints) && (
        <Notice
          message={m['plugin.manager.review.firstAuthor.message']()}
          hint={m['plugin.manager.review.firstAuthor.hint']()}
        />
      )}
      {differs && (
        <Notice
          message={m['plugin.manager.review.nameDiffers.message']({
            listing: listingName,
            name,
          })}
          hint={m['plugin.manager.review.nameDiffers.hint']()}
        />
      )}
    </div>
  );
}
