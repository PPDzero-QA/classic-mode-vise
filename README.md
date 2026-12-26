# Classic Mode for VISE

Standalone `.asi` port of **Classic Mode** from [`fxceless/bbc-mods`](https://github.com/fxceless/bbc-mods) (`mods/classic-mode`) for **VISE** (tested on **Darner** + game build `1.0.2.1`).

No need to replace `xinput1_4.dll`, VISE, or ViceHook — drop the `.asi` and `.ini` straight into `plugins/`.

## Features

- **Free combat** — guns work everywhere (no-weapon areas, calm zones, and protected non-story targets).
- **Steal any car** — steal any vehicle including locked and neighborhood cars using the vanilla break-in/minigame mechanics with full police alerts.
- **Keep story NPCs protected** — `kill_essential` and `kill_allies` are separate toggles and default to `0`.
- **Free karma** (optional, off by default) — prevents negative reputation and relationship changes.
- **Live INI reload** — edits to `classic_mode_vise.ini` are picked up every 2 seconds without restarting the game.
- **Safe chaining** — uses the inline detour engine from `bbc-mods` (`larp_loader.rs`), which chains cleanly with other hooks and verifies expected function bytes before patching.

## Installation

1. Copy `classic_mode_vise.asi` and `classic_mode_vise.ini` into your VISE `plugins/` folder (e.g. `Game\native\plugins\`).
2. Start the game as usual.
3. Check `plugins\classic_mode_vise.log` if needed — you should see:
   - `matched game_scarlett_master.exe 1.0.2.1`
   - `FREE_COMBAT hooks placed (70/70) + 1 live patch`

If `classic_mode_vise.ini` is missing, the plugin creates it automatically with the defaults below.

## Configuration (`classic_mode_vise.ini`)

```ini
free_combat = 1      ; Guns work everywhere (no-weapon areas, calm zones)
steal_any_car = 1    ; Steal any vehicle including locked/neighborhood cars
kill_essential = 0   ; Keep 0 to protect protagonists, companions & story NPCs
kill_allies = 0      ; Keep 0 to protect mission allies
free_karma = 0       ; Prevent negative reputation/relationship changes
```

## Building from Source

Requires Rust (`x86_64-pc-windows-msvc`) and MSVC Build Tools.

```powershell
cargo build --release
```

The compiled plugin is written to `target\release\classic_mode_vise.dll`. Rename it to `classic_mode_vise.asi`.

## Compatibility

- Tested with **Darner** + standalone **VISE** on `game_scarlett_master.exe` build **`1.0.2.1`** (`SizeOfImage = 184995840`, `TimeDateStamp = 0x6AF783D4`).
- If the image does not match build `1.0.2.1`, the plugin logs a warning and makes no patches.

## Credits & License

- Ported from [`fxceless/bbc-mods`](https://github.com/fxceless/bbc-mods) (`mods/classic-mode/src/lib.rs` and `payload/src/larp_loader.rs`).
- Licensed under **GPL-3.0-or-later** — see [LICENSE](LICENSE).
