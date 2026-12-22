# Tishora CORS proxy (Cloudflare Worker)

Небольшой прокси для **веб-версии** Tishora на GitHub Pages. Он нужен потому, что
`api.music.yandex.net` и `api.vk.ru` не отдают CORS-заголовки и браузер
не может обращаться к ним напрямую с чужого домена. Spotify из браузера работает
напрямую, без прокси.

В настольном приложении **Tishora.exe** прокси уже встроен в `launcher.py`
(`/__tishora/proxy`) — этот воркер для exe не нужен.

## Что делает

- принимает `GET/HEAD` и `OPTIONS` (CORS preflight);
- понимает три формата URL:
  - `https://<worker>/https%3A%2F%2Fapi.music.yandex.net%2Faccount%2Fstatus`
  - `https://<worker>/?url=https%3A%2F%2Fapi.music.yandex.net%2Faccount%2Fstatus`
  - `https://<worker>/api.music.yandex.net/account/status`
- разрешает только HTTPS-хосты `api.music.yandex.net`, `api.vk.ru`, `api.vk.com` и поддомены `*.yandex.net` (`storage.mds.yandex.net` и др. — download-info для потоков Яндекс Музыки);
- пробрасывает заголовок `Authorization` (только хостам из списка, не в `*.yandex.net`), `Accept-Language`, а для `download-info` — `X-Yandex-Music-Client`; возвращает статус и тело ответа.

## Деплой

### Вариант 1 — через Cloudflare Dashboard (без установки чего-либо)

1. Зайдите в [dash.cloudflare.com](https://dash.cloudflare.com) → **Workers & Pages** → **Create** → **Create Worker**.
2. Назовите воркер, например `tishora-proxy`, нажмите **Deploy**.
3. Откройте **Edit code**, удалите шаблон и вставьте содержимое `worker.js`, нажмите **Deploy**.
4. Скопируйте адрес вида `https://tishora-proxy.<ваш-поддомен>.workers.dev`.
5. В Tishora откройте **Сервисы и интеграции** → карточку Яндекс Музыки или VK Музыки → поле **CORS-прокси** → вставьте адрес.

### Вариант 2 — через Wrangler CLI

```bash
cd server/cloudflare-worker
npx wrangler login
npx wrangler deploy
```

Wrangler напечатает URL задеплоенного воркера.

## Проверка

```bash
curl "https://tishora-proxy.<ваш-поддомен>.workers.dev/?url=https%3A%2F%2Fapi.music.yandex.net%2Faccount%2Fstatus" \
  -H "Authorization: OAuth <токен>" -H "Accept-Language: ru"
```

Запрос без токена должен вернуть JSON с ошибкой Яндекса (например, `{"error":"proxy: host not allowed"}` — для чужого хоста).

## Безопасность

Воркер не хранит и не логирует токены: он лишь пересылает заголовок `Authorization`
в разрешённые API. Публичный `Access-Control-Allow-Origin: *` безопасен, так как
воркер не использует cookies и работает только с переданным клиентом токеном.
