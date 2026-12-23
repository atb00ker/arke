# Requirements Coverage

Maps each item in [requirements.md](requirements.md) to an issue, behavior that exists, or a scope decision. Update this table when an issue closes or a requirement changes.

| Requirement | Covered by | State |
| --- | --- | --- |
| Protect a message, with a password, a passphrase or a key file | `packages/core`, `arke protect -`, the web app | Done (#6, #7) |
| Explain what the recipient needs to open it | [How Arke protects](../how-it-works.md), and next to every result in the web app | Done (#5, #7) |
| Plain choices instead of algorithms | Password or key file, and "faster", "balanced" or "stronger" ([ADR 002](../adr/002-formats-and-defaults.md)) | Done (#5, #6) |
| Open protected content; wrong keys and invalid data are clear and change nothing | One error with its own words per case, tested in `packages/core/src/tests.rs` | Done (#6) |
| Make losing a secret understandable before people rely on it | [When the Password or Key File Is Lost](../how-it-works.md#when-the-password-or-key-file-is-lost), and a hint when a password or key file is made | Done (#5, #6) |
| Protect folders on desktop | `packages/files`, `arke protect <folder>`, the [desktop app](../../apps/dap/README.md) | Done (#10) |
| Protect folders on a phone | The [Android app](../../apps/apk/README.md) (#8). iOS is #9 and waits for the owner | Android done |
| Images, video and other files | No separate workflow: any file or folder works, read piece by piece, so size does not matter. The web app takes single files up to 512 MiB | Done |
| Keep and move protected files without an account | One ordinary file that also opens with other tools | Done |
| Sign data and check signatures | `packages/core`, `arke sign`, `arke check`, the web app | Done (#6, #7) |
| Explain that a signature does not hide the content | [Signing Is Something Else](../how-it-works.md#signing-is-something-else), the messages of the command line tool, and the notice above both pages in the web app | Done (#5, #6, #7) |
| Reusable library | `packages/core`, `packages/files`, `packages/wasm` | Done (#6) |
| REST interface | `apps/api`, optional ([ADR 003](../adr/003-optional-service.md)) | Done (#11) |
| Browser, desktop and phone experiences | The [web app](../web.md) (#7), [Linux](../../apps/dap/README.md) (#10) and [Android](../../apps/apk/README.md) (#8). iOS is #9 | iOS open |
| Local processing, no sign-in | No crate but `apps/api` can reach the network, checked by `scripts/boundaries.mjs`. The web app is tested without a connection and under a policy that allows its own files only. The Android app has no permission to use the internet | Done |
| A service makes its data handling clear before content is sent and keeps nothing | `GET /v1/privacy`, `acceptServerProcessing` and a test that nothing reaches the log | Done (#11) |
| Vetted primitives, no custom cryptography, tradeoffs written down | [ADR 002](../adr/002-formats-and-defaults.md) | Done (#5) |
| Someone unfamiliar with encryption protects a message and a second person opens it | Needs two people. `apps/web/e2e/journeys.spec.ts` runs the same steps without them, with a browser for each | Open |
| The same with a folder on a supported device, and a wrong key fails cleanly | `apps/cli/tests/journeys.rs`, `apps/web/linux/window.spec.ts` and `apps/web/android/phone.spec.ts`. Needs two people too | Open |
| MIT license | `LICENSE` | Done (#3) |

## Notes

- `idea.md` and `requirements.md` hold the supplied text. Three deliberate changes for the Markdown checks: each file has a top-level heading, headings use title case, and bold text uses Markdown instead of HTML.
- The idea calls this a private repository. The repository is public on GitHub, so nothing private belongs in it.
