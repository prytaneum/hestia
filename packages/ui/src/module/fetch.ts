import { host } from '../wire/client';
import { fromBase64, toBase64 } from '../wire/codec';

const MAX_REDIRECTS = 20;
const REDIRECTS = new Set([301, 302, 303, 307, 308]);
const NO_BODY = new Set([204, 205, 304]);

/**
 * The web `fetch` over Hestia's proxy: https to the hosts of the plugin's `network:connect`
 * grant, no cookies, an answer of at most 10 MiB within 30 s. Any status resolves; a refusal or a
 * failed request rejects with a `HestiaError`. Each redirect is a request of its own, vetted
 * again by the daemon; `redirect: 'manual'` resolves with the 3xx itself. An aborted `signal`
 * rejects at once; the daemon's request may still run to completion.
 */
export async function fetch(
  input: RequestInfo | URL,
  init?: RequestInit,
): Promise<Response> {
  const request = new Request(input, init);
  let { method, url } = request;
  let headers = [...request.headers];
  let body = new Uint8Array(await request.arrayBuffer());
  const { signal } = request;
  const aborted = new Promise<never>((_, reject) =>
    signal.addEventListener('abort', () => reject(signal.reason), {
      once: true,
    }),
  );
  for (let hop = 0; ; hop++) {
    signal.throwIfAborted();
    const answer = await Promise.race([
      host().fetch({ method, url, headers, body: toBase64(body) }),
      aborted,
    ]);
    const bytes = fromBase64(answer.body);
    if (bytes === undefined) throw new TypeError('the answer is malformed');
    const response = new Response(NO_BODY.has(answer.status) ? null : bytes, {
      status: answer.status,
      headers: answer.headers,
    });
    const location = response.headers.get('location');
    if (
      !REDIRECTS.has(answer.status) ||
      location === null ||
      request.redirect === 'manual'
    ) {
      return response;
    }
    if (request.redirect === 'error' || hop === MAX_REDIRECTS) {
      throw new TypeError(`${url} redirects too far or is not to be followed`);
    }
    const next = new URL(location, url);
    if (next.origin !== new URL(url).origin) {
      headers = headers.filter(([name]) => name !== 'authorization');
    }
    const asGet =
      answer.status === 303
        ? method !== 'HEAD'
        : answer.status <= 302 && method === 'POST';
    if (asGet) {
      method = 'GET';
      body = new Uint8Array();
      headers = headers.filter(([name]) => !name.startsWith('content-'));
    }
    url = next.href;
  }
}
