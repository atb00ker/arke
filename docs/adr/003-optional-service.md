# ADR 003: An Optional Service That Keeps Nothing

## Status

Accepted

## Context

The requirements mention a REST interface that returns the result without keeping the content, and also a promise that content stays on the device. Both cannot be true for the same request: a service sees everything it works on, including the password.

## Decision

`apps/api` offers the four actions on messages over HTTP, for programs that cannot run the library. It is a separate program that nobody has to run. No app of Arke uses it, and a check fails if one starts to depend on it.

It is honest about the difference:

- `GET /v1/privacy` says what happens to content, in one paragraph and in fields a program can show.
- Every request with content must have `"acceptServerProcessing": true`. Without it, the answer is the same paragraph and nothing is processed. This makes the developer of a calling program read it once and decide what to tell people.
- It never calls its work local, private or end-to-end encrypted.

It does less than the library on purpose:

- It never makes passwords, key files or signing keys. A secret that was made on somebody else's computer is not a secret.
- Messages up to 1 MiB only, no files.
- "Stronger" is refused in both directions, and two requests are worked on at a time, so a stranger cannot fill the memory. A limit per caller belongs in the proxy in front of it.

## What Can Be Verified

| Claim | How it is checked |
| --- | --- |
| Content is not logged | A test sends a marker in every field and in the address, at the most detailed log level, and looks for it in the log and in the error messages |
| Content is not stored | The program has no code that writes files. The image has nothing but the program, and `scripts/test-image.sh` runs it on a read-only disk |
| Memory does not reach the disk | `deploy/compose.yml` turns off swap and crash dumps for the container |

## What Cannot Be Promised

- That the operator runs this program unchanged, or does not look into its memory. A caller has no way to find out.
- That memory is wiped. Passwords are wiped after use, but the request and its text are ordinary memory until it is used again.
- What the proxy that ends TLS does. It sees the content too, and its log must not have request bodies.

People for whom this matters use an app, the command line tool or the library. The service says this too.

## Alternatives Considered

| Alternative | Why Rejected |
| --- | --- |
| No service | The requirements ask for one, and some programs cannot run Rust or WebAssembly |
| A service that takes only already protected content | It would have nothing to do |
| Attested hardware that proves which program runs | Far beyond a personal project, and people would still have to trust the hardware |
