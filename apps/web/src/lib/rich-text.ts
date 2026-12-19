import DOMPurify from 'dompurify';
import MarkdownIt from 'markdown-it';

export type RichTextFormat = 'markdown' | 'html';

const LINK_PROTOCOLS = new Set(['http:', 'https:', 'mailto:']);
const MEDIA_PROTOCOLS = new Set(['http:', 'https:']);
const EMBEDS = [
  /^https:\/\/(www\.)?youtube(-nocookie)?\.com\/embed\/[\w-]{11}/,
  /^https:\/\/player\.vimeo\.com\/video\/\d+/,
];
const EMBED_PARAMS = new Set(['start', 'end', 't']);
const STYLES = new Set(['text-align', 'float', 'image-rendering']);
const FRAME_SANDBOX = 'allow-scripts allow-same-origin allow-presentation';

const markdown = new MarkdownIt({ html: true, linkify: true });
markdown.linkify.set({ fuzzyLink: false, fuzzyIP: false });

const purify = DOMPurify(window);

function resolve(value: string | null, base: string, protocols: Set<string>) {
  if (!value) return null;
  try {
    const url = new URL(value, base);
    return protocols.has(url.protocol) ? url.href : null;
  } catch {
    return null;
  }
}

function embedSource(value: string) {
  const url = new URL(value);
  for (const key of [...url.searchParams.keys()]) {
    if (!EMBED_PARAMS.has(key)) url.searchParams.delete(key);
  }
  return url.href;
}

function allowedStyle(style: string) {
  return style
    .split(';')
    .map((rule) => rule.trim())
    .filter((rule) => STYLES.has(rule.split(':')[0]?.trim().toLowerCase()))
    .join('; ');
}

export function renderRichText(
  source: string,
  format: RichTextFormat,
  base: string,
): DocumentFragment {
  if (!purify.isSupported) {
    const fallback = document.createDocumentFragment();
    fallback.append(source);
    return fallback;
  }
  const html = format === 'markdown' ? markdown.render(source) : source;
  const fragment =
    purify.sanitize(html, {
      ADD_TAGS: ['iframe'],
      ADD_ATTR: ['allowfullscreen', 'frameborder', 'target'],
      FORBID_TAGS: ['style', 'form', 'input', 'button', 'select', 'textarea'],
      RETURN_DOM_FRAGMENT: true,
    }) ?? document.createDocumentFragment();

  for (const link of fragment.querySelectorAll('a')) {
    const href = resolve(link.getAttribute('href'), base, LINK_PROTOCOLS);
    if (href) {
      link.setAttribute('href', href);
      link.setAttribute('target', '_blank');
      link.setAttribute('rel', 'noopener noreferrer nofollow');
    } else {
      link.removeAttribute('href');
      link.removeAttribute('target');
    }
  }

  for (const media of fragment.querySelectorAll('img, video, source')) {
    const src = resolve(media.getAttribute('src'), base, MEDIA_PROTOCOLS);
    if (src) media.setAttribute('src', src);
    else media.removeAttribute('src');
    if (media.tagName === 'IMG') media.setAttribute('loading', 'lazy');
  }

  for (const frame of fragment.querySelectorAll('iframe')) {
    const src = frame.getAttribute('src') ?? '';
    if (EMBEDS.some((embed) => embed.test(src))) {
      frame.setAttribute('src', embedSource(src));
      frame.setAttribute('sandbox', FRAME_SANDBOX);
      frame.setAttribute('loading', 'lazy');
      frame.setAttribute('referrerpolicy', 'strict-origin-when-cross-origin');
    } else {
      frame.remove();
    }
  }

  for (const element of fragment.querySelectorAll('[style]')) {
    const style = allowedStyle(element.getAttribute('style') ?? '');
    if (style) element.setAttribute('style', style);
    else element.removeAttribute('style');
  }

  return fragment;
}
