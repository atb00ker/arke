# Arke Idea

## The Product

Arke makes protected exchange and signing understandable to people without a cryptography background. A sender can protect text or files and give the result to a recipient by any channel. A recipient can open it with the agreed password or their own key file. A verifier uses an independently trusted public signing key to check who signed content and whether it changed.

## User Journeys

1. A sender must choose a strong secret or the recipient's public lock, then create portable protected content with local processing by default.
2. A recipient must be able to inspect and open a result with a useful explanation when a secret, key or input is wrong.
3. A signer must be able to sign ordinary readable content and share the signature separately. A verifier must check it with the expected public key.
4. An operator may run the optional consent-based message service for integrations unable to use the local library.

## Boundaries

Keep the common journey account-free, with plain language, safe effort defaults and interoperable files. Linux, Android and the CLI support folder work. The browser supports offline use after loading and bounded individual files. Users must keep their own recovery material. Arke has no escrow or secret reset service. Publishing the source does not make user content public.

See [Features](FEATURE.md) for precise behavior and [the companion document](ARCHITECTURE.md) for its context.
