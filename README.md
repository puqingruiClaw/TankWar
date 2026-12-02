# TankWar

TankWar is a native macOS arcade game written in Rust. Defend your base across ten stages. Brick walls break under fire, ice changes how your tank stops, and each stage has its own enemy formation. Scores, settings, graphics and synthesized audio all stay on your Mac.

## Install on Apple Silicon

1. Download the arm64 DMG from [GitHub Releases](https://github.com/puqingruiClaw/TankWar/releases).
2. Open the disk image and drag **TankWar** into **Applications**.
3. Eject the image, open TankWar and press **Return** to start.

The release uses an ad hoc signature and has no Apple notarization. macOS may ask for approval in **System Settings → Privacy & Security** on first launch.

## Controls

| Action | Keys |
| --- | --- |
| Navigate menus and select | Up / Down, then Return |
| Move | Arrow keys or WASD |
| Fire | Space or J |
| Pause or resume | Escape |
| Return to the menu while paused | Q |
| Toggle sound | M |
| Enter leaderboard initials | Type three letters and press Return |

Switching away from the game pauses the battle. Return to the game window and press Escape to resume. Scores and sound preferences are stored in `~/Library/Application Support/com.puqingrui.tankwar/profile.json`.

## Build from source

On macOS, install the Xcode Command Line Tools and Rust 1.89 or later. The first build requires read access to the private MacOSAppFrame revision in [Cargo.toml](Cargo.toml).

```sh
cargo run --locked --release
```

See the [development guide](docs/DEVELOPMENT.md) for the source layout, native tests and disk image packaging.
