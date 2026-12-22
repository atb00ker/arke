# Requirements

## The Product

Arke gives an ordinary person a way to protect or sign something without learning cryptographic acronyms first. It is both a tool people can use directly and reusable capability for other software. Start from the product experience: the user should understand what is protected, what they need to get it back, and whether their data leaves their device.

## Core Journeys

- **Protect a message:** On the web, enter text, select a plain-language protection option and get an output suitable for sharing. Explain what the recipient will need to open it. Offer understandable choices for passwords/passphrases or key files instead of asking the user to pick algorithms.
- **Open protected content:** Supply the required secret and recover what was encrypted. Handle wrong keys or invalid data clearly without quietly altering the original. Make the consequences of losing a secret understandable before users rely on the tool for something important.
- **Protect files:** On desktop and phone, encrypt and decrypt folders as well as simple text. Explore useful additional file types like images or video without making each one a separate workflow. Let the user keep and move the resulting protected files independently of an account.
- **Sign data:** Support signing and checking a signature in scope for the reusable tools. The product should explain that a signature helps verify who signed or whether data changed; it does not make the contents private.

### Additional Project Details

- The project is named Arke and uses the personal repository. Provide a reusable library and REST interface, plus browser, desktop and phone experiences. Offer text encrypt/decrypt in the browser, protect with a password/passphrase or key file, and support signing through the library/tool. Investigate straightforward handling of files, folders, images, video and other use cases. Desktop and phone should support encrypting and decrypting folders.

## Privacy and Access

Favor local processing and no sign-in. A service interface, if offered, must make the data handling difference clear before the user submits content, and should not retain it. The browser and native workflows should not need an account to do ordinary local work. A library or service integration should preserve the same guarantees instead of requiring the user to trade away privacy for convenience.

### Additional Project Details

- Use understandable configuration rather than exposing algorithm acronyms as the main choices. Do not invent custom crypto; choose vetted primitives, research secure defaults and write down any meaningful performance tradeoffs.
- Prefer processing locally in browser/native apps. A REST option was discussed for returning processed data without keeping it; validate how this interacts with local-only promises. No sign-in or authorization should be necessary for ordinary local encryption.

## What to Validate

Have someone unfamiliar with encryption protect a message, send the result to a second person and have them open it with the intended secret. Repeat with a folder on a supported device, verify that an incorrect key fails cleanly, and check that users can tell the difference between encryption and signing.

## Licensing

MIT licensing is permitted for this personal project. Check existing licenses and third-party obligations before applying it; do not assume it is already in place.
