import '@remote-dom/core/polyfill';

// react-dom reads `style` when it loads and `HTMLIFrameElement` when it commits; the polyfill defines neither.
Object.defineProperty(Element.prototype, 'style', {
  configurable: true,
  get: () => ({}),
});
if (!('HTMLIFrameElement' in window)) {
  Object.defineProperty(window, 'HTMLIFrameElement', {
    configurable: true,
    value: class HTMLIFrameElement {},
  });
}
