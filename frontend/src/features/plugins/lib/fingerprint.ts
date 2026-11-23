const SHORT_BYTES = 8;

export function shortFingerprint(sha256: string): string {
  return (
    sha256
      .slice(0, SHORT_BYTES * 2)
      .toLowerCase()
      .match(/.{1,4}/g)
      ?.join(' ') ?? ''
  );
}
