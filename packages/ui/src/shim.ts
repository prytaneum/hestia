import '@remote-dom/core/polyfill';

// react-dom reads these when it loads; the polyfill defines neither.
Object.defineProperty(Element.prototype, 'style', {
  configurable: true,
  get: () => ({}),
});
window.HTMLIFrameElement ??= class HTMLIFrameElement {} as never;
