import type { Plugin } from 'vite';

const BURST_MS = 250;

const stamp = () => new Date().toISOString().slice(11, 23);

export function requestLog(): Plugin {
  let aborted: string[] = [];
  let flush: ReturnType<typeof setTimeout> | undefined;

  const noteAbort = (url: string) => {
    aborted.push(url);
    flush ??= setTimeout(() => {
      const [first, ...rest] = aborted;
      const more = rest.length ? ` (+${rest.length} more)` : '';
      console.log(`${stamp()} [request] aborted ${first}${more}`);
      aborted = [];
      flush = undefined;
    }, BURST_MS);
  };

  return {
    name: 'hestia:request-log',
    apply: 'serve',
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const started = performance.now();
        let finished = false;
        res.on('finish', () => {
          finished = true;
          if (res.statusCode >= 400) {
            const ms = Math.round(performance.now() - started);
            console.log(`${stamp()} [request] ${res.statusCode} ${req.url} ${ms}ms`);
          }
        });
        res.on('close', () => {
          if (!finished) noteAbort(req.url ?? '');
        });
        next();
      });
    },
  };
}
