# Arke for Linux

The web app in a window of its own, with files of any size and whole folders. It brings the page with it and works without a connection.

## Use It

1. Install the package with `sudo apt install ./Arke_*.deb`, and open Arke.
2. Choose **Files And Folders**, then a file or folder. Nothing else on the computer is read.
3. Lock it. The result appears next to the original, or in another folder that you choose.

The original stays as it is, and a file that is there already is never replaced: the new one gets a number. Links and special files inside a folder are left out, and Arke lists them.

Arke stays open while it works, so that nothing is left half finished. The names and public parts of your keys, and your settings, are in `~/.local/share/io.github.atb00ker.arke`. Key files are where you saved them.

## Build and Test

Install `libwebkit2gtk-4.1-dev` on Debian or Ubuntu, then run `make tools` once and `make deb`. The package lands in `packages/native/target/release/bundle/deb/`.

`make desktop-test` uses the real window on a small desktop of its own. It needs the packages `webkit2gtk-driver`, `xvfb`, `dbus` and `xdotool`.
