# Data on the Server

What the optional Arke service stores. This page follows the code as of December 2026.

**It stores nothing.** The apps, the web app and the command line tool work on the device and never use the service. It exists for programs that cannot run the library ([ADR 003](adr/003-optional-service.md)).

## What It Sees

The service does the work of a device, so what it does is **not** end-to-end encryption. While it answers a request it has all of this in memory.

| Request | Readable for the service |
| --- | --- |
| Protect | The text, and the password or the public locks |
| Open | The protected text, the password or key file, and the opened text |
| Sign | The text, the signing key with its password, and the note |
| Check | The text, the signature and the signer |

It wipes passwords after use. The request and its text are ordinary memory until it is used again.

## What Stays

| Place | Content |
| --- | --- |
| Database | There is none |
| Disk | The program writes no files, and the container's disk is read-only |
| Log | Method, route, status and duration, never content |
| Swap and crash dumps | Turned off in `deploy/compose.yml` |
| The proxy in front of it | It ends TLS and sees the content too. Its log must not have request bodies |

## What Cannot Be Encrypted

A caller cannot check that an operator runs this program unchanged. Where that matters, use the library, an app or the command line tool, which send nothing.

## Differences From the Design

None found.
