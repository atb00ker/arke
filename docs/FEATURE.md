# Arke Features

Arke lets a sender hand ordinary protected data to a recipient. They need no account, delivery service or shared machine. A person checking authorship needs a trusted public signing key. Protection alone does not establish authorship. The optional message service has a separate privacy boundary.

Supported describes behavior present in the reviewed revision. Required identifies approved work that remains. Open questions are outside those commitments.

## Feature Index

| ID | Area | Outcome | Status |
| --- | --- | --- | --- |
| [F-001](#f-001-choose-a-secret) | Passwords and recipients | Choose a secret | Supported |
| [F-002](#f-002-make-and-retain-a-key-pair) | Passwords and recipients | Make and retain a key pair | Supported |
| [F-003](#f-003-recognize-correspondents) | Passwords and recipients | Recognize correspondents | Supported |
| [F-004](#f-004-include-multiple-recipients) | Passwords and recipients | Include multiple recipients | Supported |
| [F-005](#f-005-send-text) | Content exchange | Send text | Supported |
| [F-006](#f-006-open-safely) | Content exchange | Open safely | Supported |
| [F-007](#f-007-exchange-individual-files) | Content exchange | Exchange individual files | Supported |
| [F-008](#f-008-preserve-folder-structure) | Content exchange | Preserve folder structure | Supported |
| [F-009](#f-009-sign-independently) | Authorship | Sign independently | Supported |
| [F-010](#f-010-verify-the-signer-and-content) | Authorship | Verify the signer and content | Supported |
| [F-011](#f-011-use-the-installed-site-offline) | Local interfaces | Use the installed site offline | Supported |
| [F-012](#f-012-work-on-linux) | Local interfaces | Work on Linux | Supported |
| [F-013](#f-013-use-android-storage-and-sharing) | Local interfaces | Use Android storage and sharing | Supported |
| [F-014](#f-014-automate-local-operations) | Local interfaces | Automate local operations | Supported |
| [F-015](#f-015-embed-processing) | Local interfaces | Embed processing | Supported |
| [F-016](#f-016-disclose-remote-processing) | Optional service | Disclose remote processing | Supported |
| [F-017](#f-017-process-bounded-message-requests) | Optional service | Process bounded message requests | Supported |

## Passwords and recipients

### F-001 Choose a secret

**Supported.** Accept passwords and multiword passphrases. Normalize equivalent Unicode spellings to NFC. Reject easily guessed new secrets and offer a fresh seven-word suggestion. Explain that the recipient needs the password by a different channel. Offer faster, balanced and stronger local effort levels. Stronger needs about 1 GB to open. Retain the usual level as a preference.

**Acceptance.** Weak input produces guidance and no protected result. A generated password opens a message on a second device without the sender's preferences.

### F-002 Make and retain a key pair

**Supported.** Generate a private key file and a separate shareable lock. Offer protection of the file with its own password. Warn before relying on a single copy or using an unprotected private file. Permit another copy and redisplay the public part and comparison digits.

**Acceptance.** A recipient supplies a lock, keeps the key file off the sender's machine and needs both that file and its password to open a result.

### F-003 Recognize correspondents

**Supported.** Name public keys, compare identifying digits independently and record confirmation for that key. Distinguish locks for protection from keys for verifying signatures. Do not infer trust from a matching display name.

**Acceptance.** On first use ask for confirmation. Reusing the confirmed key does not require the first-use ceremony again.

### F-004 Include multiple recipients

**Supported.** Protect once for one or more locks instead of a shared password. Include a separate spare lock for recovery. Either corresponding private file suffices. No reset service exists. For a compromised secret, replace it and protect the originals again. Old copies remain exposed to the old secret.

**Acceptance.** Lose one private file and open with the spare. With neither, obtain another copy from the sender. A public lock alone cannot open data.

## Content exchange

### F-005 Send text

**Supported.** Protect the message locally, return text suitable for copying and say which secret the recipient needs. Accept pasted protected blocks surrounded by prose. Inspect the format before prompting for a password or key.

**Acceptance.** Paste an entire email containing the protected block and recover the original line breaks. Unrecognized text produces guidance before a secret prompt.

### F-006 Open safely

**Supported.** Distinguish a wrong password, unmatched key, locked key file, damaged content and unrecognized format. Withhold unsuccessful output. Allow a corrected secret or fresh copy without altering the protected input.

**Acceptance.** A damaged download prompts a fresh copy. A correct file opened with the wrong key can be retried with the intended key.

### F-007 Exchange individual files

**Supported.** Treat images, videos and arbitrary binary files alike. Produce portable age files, usable with age 1.3 or later for locks. Browser file selection accepts one file up to 512 MiB. Native apps and CLI stream larger inputs.

**Acceptance.** A browser user with a larger video can process it locally on desktop. Opening the result recovers identical bytes.

### F-008 Preserve folder structure

**Supported.** Native clients and CLI pack a tree as a tar archive inside protection. Restore relative contents together. Keep originals. Desktop skips and lists links and special files. Native clients number duplicate destinations without silently replacing existing data.

**Acceptance.** Select a folder containing nested documents and a link on Linux. The documents survive the round trip, the omission is visible and an existing output survives.

## Authorship

### F-009 Sign independently

**Supported.** Create a distinct signing key pair. Produce a detached minisign-compatible signature over content with an optional single-line signed note. Signing leaves content readable. For confidentiality send content and signature together in a protected folder.

**Acceptance.** A reader without a decryption key can read the original signed document. The signature travels separately.

### F-010 Verify the signer and content

**Supported.** Require original content, signature and the expected public signing key. Report success and authenticated note only for a match. Surface changed content separately from a successful check.

**Acceptance.** Changing one character prevents confirmation. Returning to the original restores verification without signing again.

## Local interfaces

### F-011 Use the installed site offline

**Supported.** After loading over HTTPS or localhost, keep the app shell available offline. Fall back to saved pages on server failure or after three seconds. Preserve typed text during page changes until tab close. Persist theme, preferences, named public material and confirmation state. Keep secrets and payloads out of persistent app caches.

**Acceptance.** Disconnect after installation and reopen the page. Process text without calls to a service. Closing the tab clears the draft but preserves saved public keys.

### F-012 Work on Linux

**Supported.** Run the bundled interface offline. Select the input and optionally an output folder, defaulting to beside the original. Keep the window open during active work and restrict access to selected inputs.

**Acceptance.** Start a large folder job, try closing mid-operation and verify completion before exit.

### F-013 Use Android storage and sharing

**Supported.** On Android 11 or later choose a file or permitted directory and a destination through system grants. Use a subfolder where the storage root or Download cannot be granted. Share the completed result through another app. Exclude app data from Android backups and obscure recent-app previews on Android 13 and later.

**Acceptance.** Cancel the picker without writing. Grant a permitted subfolder, finish offline and explicitly invoke Share.

### F-014 Automate local operations

**Supported.** CLI protect and open accept a path or a dash for text. Add or remove .age by default or choose output. Repeat locks for multiple recipients. Create or show either key kind, write the public companion with .pub, suggest passwords, sign and check files with .minisig by default. Prompt privately or use the first line of a password file. Report failure to scripts.

**Acceptance.** An unattended folder round trip uses a spare lock. Checking a modified document returns failure and leaves the file intact.

### F-015 Embed processing

**Supported.** Offer reusable native message, key, signing and streaming file operations and browser bindings for local processing. Preserve compatible formats and stable machine-readable errors alongside human guidance.

**Acceptance.** Protect in a browser and open locally outside the browser. A library caller can distinguish incorrect credentials from malformed input without parsing prose.

## Optional service

### F-016 Disclose remote processing

**Supported.** Expose a privacy statement before accepting data. Explain that processing occurs on the server and content leaves the device. Require affirmative acceptance per operation. Do not store or log payloads or secrets. The local clients work independently.

**Acceptance.** Omitting consent returns a validation failure even with otherwise valid text. A request failure leaves no submitted text in logs.

### F-017 Process bounded message requests

**Supported.** Offer JSON message protection with a password at faster or balanced effort or with locks, opening with password or private file and optional file password, signing with optional note and checking against a signer. Limit to 1 MiB. Return a data result or stable code and explanation. Reject invalid options (400), timeout (408), size (413), wrong format (415) and content failures (422). Plain HTTP defaults to loopback port 3000 or all interfaces in the image. No built-in login. External exposure needs TLS, rate controls and body-free logs.

**Acceptance.** Stronger remote effort is refused. A valid check returns the signed note. An oversized upload produces no output.

## Open Questions

Independent novice handoff and physical-device interoperability across all combinations remain unverified. The early private-repository premise has changed. Public distribution does not make local content public.
