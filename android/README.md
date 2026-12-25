# Tasqlet Android

The Android companion of [Tasqlet](../README.md): one task in focus, a short queue of what comes
next, ideas and finished items on your phone – synced end-to-end encrypted through storage you
choose, without a cloud of ours.

Status: early preview (`0.1.0`, UI currently in German). Focus task, queue, ideas, finished items,
notes, checklists, noted dates, linked resources, the "New" home-screen shortcut with drafts,
sharing links or text from other apps, and encrypted sync with Tasqlet Desktop work. The concept,
decisions and roadmap (in German) are in [`docs/`](docs/) and [`../ROADMAP.md`](../ROADMAP.md).

## Install

Requires **Android 13 or newer**.

- **Automatic updates with [Obtainium](https://obtainium.imranr.dev/):** import
  [`obtainium-spexlets.json`](https://bespex.github.io/obtainium-spexlets.json) (tracks the
  `android-v*` GitHub releases of Daylet, Maillet and Tasqlet).
- **Direct APK:** download `tasqlet-<version>.apk` from the
  [releases](https://github.com/bespex/Tasqlet/releases) named *Tasqlet Android* (`android-v*`),
  open it on your phone and allow your browser to install apps when Android asks.
- **F-Droid / IzzyOnDroid:** planned (a dedicated be spex F-Droid repository and IzzyOnDroid listing
  are in preparation).

> **Google Play Protect notice:** Because the APK is signed with our own release key and installed
> outside the Play Store, Google Play Protect may ask for confirmation on first install. You can
> verify the downloaded file with the `.sha256` checksum or `gh attestation verify` from the release.

## First-time setup & pairing with Desktop

1. You can use Tasqlet Android standalone right away, or pair it with **Tasqlet Desktop**.
2. To pair with Desktop: configure your sync storage (S3/WebDAV/compatible storage) in Tasqlet
   Desktop settings, display the pairing QR code, and scan it from Tasqlet Android settings. All
   data is encrypted end-to-end before leaving your devices.

## Build from source

Requires Java 21, Android SDK (API 36), NDK `28.2.13676358`, Rust (stable with targets
`aarch64-linux-android` and `x86_64-linux-android`) and `cargo-ndk`.

```sh
./gradlew testDebugUnitTest lintDebug assembleDebug
```

A release is built and published by `.github/workflows/android-release.yml` when a tag
`android-v<versionName>` is pushed (matching `versionName` in `app/build.gradle.kts` and accompanied
by `release-notes/android-<versionName>.md`). The signing key is stored in repository secrets and
never committed.

## License

MIT, see [`../LICENSE`](../LICENSE).
