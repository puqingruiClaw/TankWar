# Developing TankWar for macOS

## Native source layout

Cargo builds the application starting at [desktop/main.rs](../desktop/main.rs). MacOSAppFrame creates the AppKit window and native menus. The game view receives input, advances the simulation on a timer and draws the current state through Core Graphics.

| Area | Responsibility |
| --- | --- |
| [ui.rs](../desktop/ui.rs) and [session.rs](../desktop/session.rs) | Window events, keyboard input, pause and resume, and screen transitions |
| [game/](../desktop/game/) and [levels.rs](../desktop/levels.rs) | Movement, combat, enemy behavior and the ten-stage campaign |
| [render.rs](../desktop/render.rs) and [render/](../desktop/render/) | Menus, battlefield graphics and the heads-up display |
| [audio.rs](../desktop/audio.rs) and [storage.rs](../desktop/storage.rs) | Synthesized music and effects, local scores and preferences |

## Check a change

For a level edit, run `cargo test --locked levels::tests`. For a game rule, run `cargo test --locked game::tests`. The session tests cover keyboard navigation and recording a score after a game. The storage tests use temporary directories.

For a release, run the complete native checks from the project root.

```sh
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Cargo needs the pinned private framework and registry sources on the first build. If your Git credentials are configured for the command-line client, use `CARGO_NET_GIT_FETCH_WITH_CLI=true cargo fetch --locked`. With the sources cached, `CARGO_NET_OFFLINE=true` enables offline builds.

## Build the app and disk image

```sh
./scripts/bundle.sh --dmg
```

The [packaging script](../scripts/bundle.sh) builds the release binary, renders the app icon, signs the app bundle with an ad hoc signature and creates a compressed DMG with an Applications shortcut. It reads the app version from the Cargo manifest and the architecture from the compiled executable. An existing disk image at the destination prevents accidental replacement.

The default output directory is `target/bundle/`. Set `CARGO_TARGET_DIR` to choose a separate build directory. For a local app bundle alone, run `./scripts/bundle.sh`.
