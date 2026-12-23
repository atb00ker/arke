# The Web App

`make web` builds it into `apps/web/dist`. These are plain files: any web server can send them, and nothing runs on the server. [ADR 004](adr/004-web-app.md) has the decisions.

## Put It on a Web Server

- Use HTTPS. Without it, anybody on the way can change the page.
- Send `index.html` for addresses that are not a file, such as `/unlock/text`.
- Let browsers keep `/static` for a year. The names change with the content. Without this, an open page does not work without a connection.
- Send a policy that allows the page its own files and nothing else. A page that somebody tampered with then still cannot send content to another server.

```nginx
server {
  root /srv/arke;

  add_header Content-Security-Policy "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; connect-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; manifest-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'" always;
  add_header X-Content-Type-Options nosniff always;
  add_header Cache-Control $arke_cache always;

  location / {
    try_files $uri /index.html;
  }
}

# Outside of `server`:
map $uri $arke_cache {
  ~^/static/ "public, max-age=31536000, immutable";
  default    "no-cache";
}
```

The browser tests run with the same policy (`apps/web/e2e/server.mjs`).

## What the Browser Remembers

| Where | What |
| --- | --- |
| `arke.keys` | Names, public halves and digits of keys, and whether the digits were compared |
| `arke.preferences` | The theme and the usual protection level |
| `app-files-…` (cache) | The page's own files, so it opens without a connection ([pwa.md](pwa.md)) |

Text a person types stays while they move between the pages and is gone when the tab closes.
