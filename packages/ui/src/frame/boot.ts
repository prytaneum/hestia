import { bootstrap, decodeEntry } from './bootstrap';

bootstrap({
  window,
  entry: decodeEntry(
    document.getElementById('hestia-entry')?.textContent ?? '',
  ),
  spawn(source, onError) {
    const url = URL.createObjectURL(
      new Blob([source], { type: 'text/javascript' }),
    );
    const worker = new Worker(url);
    worker.onerror = (event) => onError(event.message);
    return {
      postMessage: (message, transfer) => worker.postMessage(message, transfer),
      terminate() {
        worker.terminate();
        URL.revokeObjectURL(url);
      },
    };
  },
});
