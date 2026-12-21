/**
 * Novera CORS proxy — Cloudflare Worker
 * -------------------------------------
 * Нужен только веб-версии Novera (GitHub Pages): API Яндекс Музыки и SoundCloud
 * не отдают CORS-заголовки, поэтому браузер не может обращаться к ним напрямую.
 * В приложении Novera.exe такой прокси уже встроен в launcher.py и не требуется.
 *
 * Поддерживаемые форматы запроса:
 *   GET https://<worker>/https%3A%2F%2Fapi.music.yandex.net%2Faccount%2Fstatus
 *   GET https://<worker>/?url=https%3A%2F%2Fapi.music.yandex.net%2Faccount%2Fstatus
 *   GET https://<worker>/api.music.yandex.net/account/status
 *
 * Разрешены только HTTPS-запросы к хостам из ALLOWED_HOSTS; метод — GET/HEAD.
 * Заголовки Authorization и Accept-Language пробрасываются в upstream.
 */
const ALLOWED_HOSTS = new Set([
  'api.music.yandex.net',
  'api-v2.soundcloud.com',
  'api.spotify.com',
]);

const CORS = {
  'Access-Control-Allow-Origin': '*',
  'Access-Control-Allow-Methods': 'GET, HEAD, OPTIONS',
  'Access-Control-Allow-Headers': 'Authorization, Accept-Language, Accept, Content-Type, Range',
  'Access-Control-Max-Age': '86400',
};

function json(obj, status) {
  return new Response(JSON.stringify(obj), {
    status,
    headers: { 'Content-Type': 'application/json; charset=utf-8', 'Cache-Control': 'no-store', ...CORS },
  });
}

function resolveTarget(url) {
  if (url.searchParams.has('url')) return url.searchParams.get('url') || '';
  const raw = url.pathname.replace(/^\/+/, '');
  if (!raw) return '';
  let decoded = raw;
  try { decoded = decodeURIComponent(raw); } catch (e) { /* оставляем как есть */ }
  if (/^https?:\/\//i.test(decoded)) return decoded;
  if (/^[a-z0-9.-]+\.[a-z]{2,}(:\d+)?(\/|$)/i.test(decoded)) return 'https://' + decoded;
  return decoded;
}

export default {
  async fetch(request) {
    if (request.method === 'OPTIONS') return new Response(null, { status: 204, headers: CORS });
    if (request.method !== 'GET' && request.method !== 'HEAD') return json({ error: 'proxy: method not allowed' }, 405);

    const url = new URL(request.url);
    const target = resolveTarget(url);
    let u;
    try { u = new URL(target); } catch (e) { return json({ error: 'proxy: bad url' }, 400); }
    if (u.protocol !== 'https:' || u.port && u.port !== '443' || !ALLOWED_HOSTS.has(u.hostname.toLowerCase())) {
      return json({ error: 'proxy: host not allowed', hosts: [...ALLOWED_HOSTS] }, 400);
    }

    const headers = new Headers();
    headers.set('User-Agent', 'Novera/1.0');
    headers.set('Accept', 'application/json');
    headers.set('Accept-Language', request.headers.get('Accept-Language') || 'ru');
    const auth = request.headers.get('Authorization');
    if (auth) headers.set('Authorization', auth);

    let upstream;
    try {
      upstream = await fetch(u.toString(), { method: request.method, headers, redirect: 'follow' });
    } catch (e) {
      return json({ error: 'proxy: upstream unavailable' }, 502);
    }

    const out = new Headers();
    out.set('Content-Type', upstream.headers.get('Content-Type') || 'application/json; charset=utf-8');
    out.set('Cache-Control', 'no-store');
    for (const [k, v] of Object.entries(CORS)) out.set(k, v);
    return new Response(upstream.body, { status: upstream.status, headers: out });
  },
};
