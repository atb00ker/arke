# Arke for Android

The web app in an app of its own, for Android 11 or later, with files of any size and whole folders. It brings the page with it and works without a connection.

## Use It

1. Install the APK. Android asks once whether the source may install apps.
2. Tap **Lock Files** and choose a file or folder. Android asks whether Arke may use this folder.
3. Choose where the result goes, and lock it. **Share** sends it with another app.

The original stays as it is, and a file that is there already is never replaced: the new one gets a number. Android does not open the main folder of the phone or **Download** to any app, so choose a folder inside of it.

## Private by Design

- **The app has no permission, not even for the internet.** It sees the files and folders that you choose, until it is closed.
- Android backups leave it out, and the recent apps screen shows nothing of it (Android 13 or later).
- It remembers the names and public parts of your keys, and your settings. Key files are where you saved them.

## Parts

| Path | Role |
| --- | --- |
| [`packages/native`](../../packages/native/README.md) | Locking, unlocking and signing |
| `gen/android/…/DevicePlugin.kt` | Android's picker, and the files and folders behind it |
| `gen/android/…/MainActivity.kt` | Bars, back button, recent apps |

The rest of `gen/android` comes from `tauri android init`.

## Build and Test

Install Java 21, the Android SDK (`ANDROID_HOME`) and its NDK (`NDK_HOME`), and the Rust target `aarch64-linux-android`. Then run `make tools` once and `make apk`. The APK lands in `gen/android/app/build/outputs/apk/universal/release/`. It carries your machine's debug key, so an APK from another machine replaces it only after an uninstall.

The test uses the app on an emulator. It needs KVM and the Rust target `x86_64-linux-android`.

```sh
make web
pnpm --filter @arke/apk tauri android build --apk --target x86_64 --features testing
bash scripts/android-emulator.sh
ARKE_APK="$PWD/apps/apk/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk" \
  pnpm --filter @arke/web test:android
```
