import { cn } from 'cn';
import { useLayoutEffect, useRef } from 'react';

import { type RichTextFormat, renderRichText } from '@/lib/rich-text';

export function RichText({
  source,
  format,
  base,
  className,
}: {
  source: string;
  format: RichTextFormat;
  base: string;
  className?: string;
}) {
  const ref = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    ref.current?.replaceChildren(renderRichText(source, format, base));
  }, [source, format, base]);

  return (
    <div
      ref={ref}
      className={cn(
        'prose prose-sm max-w-none select-text dark:prose-invert prose-a:text-ember prose-img:my-1 prose-img:inline-block prose-img:max-w-full [&_iframe]:aspect-video [&_iframe]:h-auto [&_iframe]:w-full [&_iframe]:max-w-xl',
        className,
      )}
    />
  );
}
