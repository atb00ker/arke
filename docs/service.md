# The Optional Service

A small web service that protects, opens, signs and checks messages for programs that cannot run the library. **Content sent to it leaves the device.** Read [ADR 003](adr/003-optional-service.md) for what it can and cannot promise and [Data on the Server](server-data.md) for what it sees, and prefer the library, the browser package or the command line tool.

## Run It

```sh
make server                                        # For development, on http://localhost:3000
docker compose -f deploy/compose.yml up --build    # The hardened container
```

| Variable | Default | Meaning |
| --- | --- | --- |
| `HOST` | `127.0.0.1`, and `0.0.0.0` in the image | Address to listen on |
| `PORT` | `3000` | Port to listen on |
| `RUST_LOG` | `info` | Log level. No level logs content |

It speaks plain HTTP and has no sign-in. Before others can reach it, put a proxy in front that ends TLS, limits the requests per caller and does not log request bodies. It needs up to 512 MiB of memory for two requests at a time, plus a little for itself.

## Requests

Send JSON of up to 1 MiB with `POST`. A right answer is `{ "data": ... }`. Every request needs `"acceptServerProcessing": true`, which says that you read `GET /v1/privacy` and that your users know where their content goes.

| Address | Fields | Answer |
| --- | --- | --- |
| `GET /v1/privacy` | | `processedOn`, `contentLeavesDevice`, `contentStored`, `contentLogged`, `statement` |
| `POST /v1/messages/protect` | `text`, and either `password` with an optional `effort` (`faster` or `balanced`), or `locks` | `text` |
| `POST /v1/messages/open` | `text`, and either `password`, or `keyFile` with an optional `keyPassword` | `text` |
| `POST /v1/messages/sign` | `text`, `signingKey`, optional `keyPassword` and `note` | `signature` |
| `POST /v1/messages/check` | `text`, `signature`, `signer` | `note` |
| `GET /health` | | `ok` |

```sh
curl -s http://localhost:3000/v1/messages/protect --json '{
  "acceptServerProcessing": true,
  "text": "Meet me at noon",
  "password": "ocean-lamp-seven-gravel-tulip"
}'
```

The service does not make passwords or keys. Make them on your device with `arke password`, `arke key new` or `arke signing-key new`.

## Errors

An error is `{ "error": "...", "code": "..." }`. The text is for people, the code is for programs and does not change.

| Status | Codes |
| --- | --- |
| 400 | `SERVER_PROCESSING_NOT_ACCEPTED`, `VALIDATION_ERROR` |
| 408 | `REQUEST_TIMEOUT` |
| 413, 415 | `PAYLOAD_TOO_LARGE`, `UNSUPPORTED_MEDIA_TYPE` |
| 422 | The codes of the library, such as `WRONG_PASSWORD`, `WEAK_PASSWORD`, `DAMAGED` or `CHANGED` (`packages/core/src/error.rs`) |
