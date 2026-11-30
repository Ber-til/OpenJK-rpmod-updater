# OpenJK-rpmod Updater (retired)

**This updater is no longer needed, and no longer works.** From Nov 29th 2026, [OpenJK-rpmod](https://github.com/Ber-til/OpenJK-rpmod) is part of the RPMod Launcher, as an asset you can download and update through the official RPMod Launcher, following its 0.5.2 update.

- **Windows:** update the RPMod Launcher to version 0.5.2 or newer with the web installer from the [RPMod website](https://rpmod.jediholo.net/), and keep using the Launcher from then on.
- **Linux and macOS:** use RPMod's `RPMod-Updater.sh` script, which does the same thing. It's in the `rpmod` folder of your GameData. If you don't have it, take it from the Linux bundle on the [RPMod website](https://rpmod.jediholo.net/) (for macOS too). From that `rpmod` folder, run `./RPMod-Updater.sh`.

The last version, 0.3.0, only shows this notice. Updaters from 0.2 on are offered it when they're opened. It doesn't look for the game, go online or change the game. It only removes the old updater that updating leaves beside it on Windows.

## Building

It's Rust, with [egui](https://github.com/emilk/egui) for the window: `cargo build --release`. On Linux the window needs `libxkbcommon-dev libgl1-mesa-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev`.

GitHub Actions builds all three systems when a `v*` tag is pushed, and makes a release with them. Updaters from 0.2 find it by its files' names, so those can't change.
