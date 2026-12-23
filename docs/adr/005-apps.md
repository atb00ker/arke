# ADR 005: The Apps Are the Web App With Folders

## Status

Accepted. The owner can change the defaults.

## Context

A browser cannot take a whole folder and give one back, holds each file in memory and depends on the server that sends the page. The desktop app (#10) and the Android app (#8) are for folders, large files and people who want nothing to change behind their back.

## Decision

- **One set of screens.** Both apps are Tauri 2 shells around `apps/web`, which they bring along. The phone gets a start page with large buttons instead of the header, like in the owner's design.
- **Files and folders go through Rust,** in `packages/native`, read and written piece by piece. Text, keys and passwords stay with the WebAssembly library, like in a browser.
- **The page never gets a path.** The person chooses in a dialog of the system, and the page gets a number for the choice. A mistake in the page can therefore not reach any other file.
- **The name is free or gets a number.** On a computer the result goes next to the original unless the person chooses another folder. Android tells an app nothing about the folder around a file, so there the person chooses it once.
- **Unfinished work has a hidden name** and is deleted after a failure. The desktop window stays open until the work is done.
- **Android's own picker instead of access to all files.** The app has no permission, not even for the internet, and a check in the workflow keeps it so.
- **The apps have a Cargo workspace of their own,** because they need WebKitGTK or the Android NDK.

These parts of the design are left out: the list of locked folders and the archive, because a list of what somebody hides is itself worth hiding, and files move without telling Arke. The name ends in `.age` instead of `.arke`, so that other programs open it ([ADR 002](002-formats-and-defaults.md)). There is no recovery key (ADR 002).

## Consequences

- A change to a screen reaches the browser and both apps.
- When Android ends the app in the middle, a hidden file `.arke-unfinished` can stay behind. It is still protected when it came from locking. A folder that was being unlocked is not, so look for hidden files in the place you chose.
- Android does not let the app keep the time of the last change of unlocked files.
- An app stays at its version until somebody installs a new one, because nothing looks for updates.

## Alternatives Considered

| Alternative | Why Rejected |
| --- | --- |
| Separate screens in Kotlin and GTK | Three times the screens to keep right, for the same steps |
| Access to all files on Android | It shows Arke everything, and stores refuse it for apps that do not need it |
| Folders through the page, as a list of files | Browser engines differ, and every file would pass through the memory of the page |
