# ADR 004: The Web App Keeps No Secrets

## Status

Accepted. The owner can change the defaults.

## Context

The web app (#7) is for people who will not install anything. A web page has two weaknesses that a program does not have: whoever controls the web server controls the page, and a browser can lose or leak what it stores.

## Decision

- **Everything runs in the browser.** The library is WebAssembly. The page asks its server for its own files and for nothing else, and has no form, log or count that could carry content out. The optional service of [ADR 003](003-optional-service.md) is not offered as a choice.
- **Each piece of work gets its own worker,** which ends afterwards. The page does not freeze, and the memory with the password goes away with the worker.
- **Key files are saved by the person, not by the browser.** Making a key file ends with saving it, and using it means choosing it. The browser remembers the public half, a name and the digits to compare. Clearing the browser's data therefore never destroys a key, and somebody who gets into the browser finds none.
- **Text and single files up to 512 MiB.** The page holds a file and its result in memory. Folders need an [app](005-apps.md) or the command line tool. A protected folder opens as a `.tar` file.
- **Passwords to protect with are visible while they are typed,** because a mistake nobody sees locks everyone out. Passwords to open with are hidden, with a button to show them.

The look follows the owner's preliminary design. These parts of it are left out, because they contradict earlier decisions or nothing stands behind them: the choice to work on a server (ADR 003), a recovery key of 12 words ([ADR 002](002-formats-and-defaults.md)), check words instead of the 30 digits (ADR 002), a list of locked folders, and an archive.

## Consequences

- People have to trust the server that sends the page. The [apps](005-apps.md) and the command line tool do not have this weakness. [The web app](../web.md) lists the headers that limit what a changed page could do.
- Whoever wants to sign often chooses the file each time.
- The passwords and text a person types are ordinary memory of the browser until the tab closes. JavaScript cannot wipe them.

## Alternatives Considered

| Alternative | Why Rejected |
| --- | --- |
| Key files in the browser's storage | Browsers delete it without asking, and every script of the page can read it |
| Keys that the browser never gives out (WebCrypto) | They cannot be copied, so they cannot be kept safe, and the browser does not have the ones Arke needs |
| One worker for everything | Its memory keeps passwords and large files until the tab closes |
