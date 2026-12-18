# Shade

Move and resize windows on your Mac with the keyboard. Shade is a small menu bar app, native on
Apple Silicon, with a Liquid Glass interface.

## Install

Shade needs a Mac with Apple Silicon and macOS 26 or later.

1. Download the latest `Shade-x.y.z.dmg` from [Releases](https://github.com/vincenzorm117/shade/releases).
2. Open it and drag Shade to Applications.
3. Open Shade. If macOS says it can't verify the app, go to **System Settings › Privacy & Security**,
   scroll down and click **Open Anyway**. This is needed once per version, as releases aren't notarized yet.
4. Click **Open System Settings** in Shade's window and turn Shade on under **Accessibility**. macOS
   requires this for any app that moves other apps' windows.

After an update, you may have to remove Shade from the Accessibility list and add it again.

## Shortcuts

| Action | Shortcut | Action | Shortcut |
| --- | --- | --- | --- |
| Center | ⌥⌘C | Next Display | ⌃⌥⌘→ |
| Fullscreen | ⌥⌘F | Previous Display | ⌃⌥⌘← |
| Left Half | ⌥⌘← | Next Third | ⌃⌥→ |
| Right Half | ⌥⌘→ | Previous Third | ⌃⌥← |
| Top Half | ⌥⌘↑ | Make Larger | ⌃⌥⇧→ |
| Bottom Half | ⌥⌘↓ | Make Smaller | ⌃⌥⇧← |
| Upper Left | ⌃⌘← | Undo | ⌥⌘Z |
| Lower Left | ⌃⇧⌘← | Redo | ⌥⇧⌘Z |
| Upper Right | ⌃⌘→ | | |
| Lower Right | ⌃⇧⌘→ | | |

- Press a shortcut for a half or a corner again to switch between ½, ⅔ and ⅓ of the screen.
- Next and Previous Third go through three columns, then three rows.
- Undo and Redo remember the last 50 positions for each app.

Change any shortcut in Preferences. They are saved in
`~/Library/Application Support/Shade/Shortcuts.json`, which you can also edit while Shade isn't running.

To keep shortcuts from interfering with an app, choose **Disable › for …** in Shade's menu. They are
always off in Photoshop and Steam.

## Build

```sh
cargo test --workspace
Scripts/build-app.sh 1.0.0                                # writes build/Shade.app
Scripts/make-dmg.sh build/Shade.app build/Shade-1.0.0.dmg
```

This needs a recent stable [Rust](https://rustup.rs) and Xcode 26 or later, or its Command Line Tools.

### Release

Push a tag such as `v1.2.3`, and GitHub Actions publishes a release with the DMG and its checksum.

To sign and notarize releases, add these repository secrets: `MACOS_CERT_P12` (a Developer ID
Application certificate, base64-encoded), `MACOS_CERT_PASSWORD`, `NOTARY_APPLE_ID`, `NOTARY_TEAM_ID`
and `NOTARY_PASSWORD` (an app-specific password).

## Code

| Crate | What it does | Depends on Shade |
| --- | --- | --- |
| `hotkey-kit` | Global shortcuts: key combos, registration, storage and a recorder control | No |
| `window-kit` | Other apps' windows: finding, moving and resizing them across displays | No |
| `shade-core` | The window actions and where each one puts a window | – |
| `shade` | The app | – |

Shade is written in Rust, and uses AppKit through the [objc2](https://github.com/madsmtm/objc2)
crates. `hotkey-kit` and `window-kit` don't know about Shade, so other apps can use them as
dependencies. They build on two small crates of their own: `geometry`, the rectangles that
windows and screens are measured in, and `unified-log`, which writes to the system log.

Shade was first written in Swift. Where the tests compare results with files in a `fixtures`
folder, those results were written by the Swift code, to make sure that the Rust code does the same.

The scripts in `Scripts` read everything specific to Shade from `config.env`.
