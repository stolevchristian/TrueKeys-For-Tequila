# TrueKeys For Tequila

Gets [truekeys](https://github.com/FiveNine/truekeys) working with the Native PC renderer in
[Tequila](https://github.com/recompdev/tequila).

This is a fork. truekeys is made by FiveNine and its contributors, and everything it does with your
keyboard and mouse is their work. What I added is a way for it to load in Tequila's native mode, plus
the fixes it needed once it was in there. The original README is in
[README-truekeys.md](README-truekeys.md).

If you play on Tequila's classic renderer you don't need this. Use normal truekeys there.

## Install

You need the game build that truekeys supports (the hash is in the
[original README](README-truekeys.md#supported-build)) and Tequila with native mode. I wrote this
against Tequila 0.7.1.

1. Install normal truekeys from [its releases](https://github.com/FiveNine/truekeys/releases) into
   your game folder. Tick **I use VODKA** in the installer. Tequila is a VODKA fork and reads the same
   settings, so that option works for it too.
2. Download the zip from this repo's Releases and put `truekeys.asi` in the `mods` folder next to
   `tequila.exe`. Make the folder if you don't have one. Don't put the file in the game folder.
3. Open `bindings.ini` in the game folder and check these two lines:

   ```ini
   Enabled = 0
   Prompts = xbox
   ```

4. In Tequila, leave **Settings > Keybinds > Keyboard and mouse** turned on.
5. Turn on **Experimental: Native PC renderer** and start the game.

Your keys are in `truekeys.ini` in the game folder, same as always. The binds on Tequila's own keybind
page do nothing while truekeys is in use.

To remove it, delete `truekeys.asi`. That leaves the normal truekeys install alone.

### Two settings that are easy to get wrong

**Enabled and "Keyboard and mouse" are not the same switch.** `Enabled = 0` turns off Tequila's own
keyboard controls, which is what you want, because they hook the same parts of the game as truekeys.
The *Keyboard and mouse* switch in the launcher stops all key presses from reaching the game.
truekeys reads them from the game, so with that off it gets nothing.

**Saving keybinds in Tequila's launcher removes `Enabled = 0`.** The launcher rewrites the file
without that line, and no line means on. With `vodka = on` in `truekeys.ini` (the installer option
sets it) truekeys puts it back the next time you start and asks you to restart once.

## What was broken

truekeys installs itself as `amd_fidelityfx_loader_xbox.dll`, a DLL that ships with the game. VODKA
loaded that file, and so does Tequila's classic renderer, so truekeys started along with the game.

Native mode works differently. It makes a Windows exe out of your game and starts that. The FidelityFX
loader is on its list of libraries it doesn't need, so the file never gets loaded and truekeys never
runs. You don't get an error or a truekeys log. The keys just don't do what truekeys should make them do.

## How it's fixed

Native mode does load `.asi` files from `mods`, and it adds its own sections to the end of the exe
without moving any of the game's code. The addresses truekeys uses are still right. So this is truekeys
built as an `.asi`, with four changes:

- **Startup** (`crates/runtime/src/asi.rs`). It checks that the process is Tequila's native exe and
  that it was made from the supported build. In any other program it does nothing, so you can leave it
  in `mods` when you switch back to classic.
- **Finding the game folder** (`crates/host/src/sys.rs`). The native exe runs from Tequila's folder, so
  the path comes from `LARP_GAME_DIR`, which Tequila sets.
- **Windows functions** (`crates/host/src/win.rs`). Mods load before Tequila has filled in all of the
  game's imports, so these are looked up in Windows directly.
- **Controller input** (`crates/host/src/detour.rs`, `crates/controls/src/hooks.rs`). truekeys hooks
  the calls inside the game's controller update. Tequila replaces that whole function, so those calls
  never run. Tequila's version still calls the game's four functions for buttons, triggers and sticks,
  so I hook those at the start instead. The code checks that the first instructions can be moved
  safely. If they can't, the controller hooks stay off and the log says why.

## If it doesn't work

Set `log = on` in `truekeys.ini`, start the game, and look in the game folder.

- **No `truekeys.log`:** the mod didn't load. Check that `truekeys.asi` is in the right `mods` folder
  and that there's no `all-off.txt` in it. Tequila's log ending in `-native.log` lists the mods it
  loaded.
- **There's a log but the keys do nothing:** *Keyboard and mouse* is probably off in Tequila.
- **Keys do two things, or the camera fights you:** `Enabled` is back to `1` or missing.
- **Wrong button icons:** set `Prompts = xbox`.

If you open an issue, attach `truekeys.log`, the newest `truekeys-run<N>.log` and the `-native.log`.
Please report native mode problems here and not to truekeys or Tequila.

## Build

You need [rustup](https://rustup.rs). It installs the right toolchain by itself.

```sh
cargo build --release -p truekeys-runtime --features asi --target-dir target/asi
```

Rename `target/asi/x86_64-pc-windows-msvc/release/truekeys_runtime.dll` to `truekeys.asi`.

Tests, on Linux:

```sh
cargo test --target x86_64-unknown-linux-gnu -p truekeys-host -p truekeys-controls -p truekeys-runtime
```

## Credits

- [FiveNine](https://github.com/FiveNine/truekeys) and contributors: truekeys
- Christian Stolev: the Tequila native port
- Claude (Anthropic): co-author of the port
- [recompdev](https://github.com/recompdev/tequila) and the projects Tequila builds on

This isn't affiliated with truekeys, Tequila or the game's publisher. There are no game files in here,
and you need your own copy.

## License

[GPL-3.0](LICENSE), the same as truekeys. This is a modified version, forked from truekeys commit
`3903c49` and changed in December 2026. The git history shows what changed. Pictures and fonts from
other people are listed with their licenses in [THIRD-PARTY.md](THIRD-PARTY.md).
