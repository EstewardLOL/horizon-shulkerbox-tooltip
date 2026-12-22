# Shulker Box Tooltip for Horizon

A client-side, sandboxed **WebAssembly (`.hmod`)** mod for **Horizon (Minecraft 26.3 in Rust)** that adds color-matched hover previews for shulker boxes, bundles, and container items.

Inspired by **[ShulkerBoxTooltip](https://modrinth.com/mod/shulkerboxtooltip)** on Modrinth.

> **Target Build:** Horizon Nightly **2026-12-20** (`c666da0` / `c666da0ce8ba97d5542e9d321d40f9df10455e29`)  
> **Mod ID:** `shulkerboxtooltip` · **API:** `0.2` · **Side:** Client-only (works in singleplayer & vanilla/multiplayer servers)

---

## Features

- **Color-matched preview cards** with real item icons, beveled slot frames, gradient borders, and formatted stack counts (`64`, `999`, `1.7k`, `12k`).
- **Broad container support:**
  - All **17 shulker box** colors
  - All **17 bundle** colors
  - Other items carrying `minecraft:container` data (chests, trapped chests, barrels, ender chests, dispensers, droppers, hoppers, furnaces, blast furnaces, smokers, brewing stands, crafters, chiseled bookshelves, and compatible modded containers)
- **Compact & Full Grid views:**
  - **Compact:** Groups identical item/component stacks in first-seen order with summed counts.
  - **Full Grid:** Preserves exact NBT slot indices (e.g. `9×3` for shulker boxes).
  - Hold your configured **View Toggle Key** (default **`Shift`**) to switch views on the fly.
- **Lock Preview & inner-item inspection:**
  - Hold your **Lock Preview Key** (default **`Ctrl`**) to lock the preview card in place.
  - Move your cursor inside the locked grid to highlight slots and view **full vanilla tooltips** (enchantments, durability, potions, lore, F3+H IDs) for items inside the container.
  - Release the key or close/change screens to unlock cleanly.
- **Unified tooltips:** Replaces plain vanilla container text tooltips and optionally hides the built-in bundle grid.
- **Optional keybind hints:** `Show Hints` toggle (off by default) that dynamically matches your actual configured modifier and lock keys.
- **In-game settings menu:** Full categorized config under **Options → Mods → Shulker Box Tooltip**, synced to `config/shulkerboxtooltip.toml`.
- **Sandboxed WASM:** Runs safely inside Horizon's WebAssembly sandbox with zero native compilation required for players.

---

## Installation

1. Grab `shulkerboxtooltip.hmod` from the repository's **Releases** or **GitHub Actions** artifacts (or build it below).
2. Drop `shulkerboxtooltip.hmod` into your Horizon instance's `horizon-mods/` folder.
3. Launch **Horizon Nightly `2026-12-20` (`c666da0`)**.
4. Configure anytime via **Options → Mods → Shulker Box Tooltip**.

---

## Controls & Settings

Open **Options → Mods → Shulker Box Tooltip** (synced to `config/shulkerboxtooltip.toml`):

### General
| Setting | Default | Description |
| --- | --- | --- |
| **Enable Previews** | `On` | Master toggle for all hover previews. |
| **Preview Mode** | `Always` | `Always`, `Hold Shift`, or `Never`. |
| **Default View** | `Compact` | Choose between `Compact` and `Full Grid`. |
| **Modifier Toggles View** | `On` | Hold the modifier key to swap between Compact and Full views. |
| **View Toggle Key** | `Shift` | `Shift`, `Ctrl`, or `Alt` (shown when modifier toggling is on). |
| **Lock Preview Key** | `Ctrl` | Hold `Ctrl`, `Alt`, or `Shift` to lock and inspect inner items (`Off` to disable). |
| **Show Hints** | `Off` | Show keybind hints along the bottom of preview cards. |
| **Tooltip Position** | `Below` | Anchor relative to cursor: `Below`, `Above`, or `Side`. |

### Containers
| Setting | Default | Description |
| --- | --- | --- |
| **Show Shulker Boxes** | `On` | Preview all 17 shulker box colors. |
| **Show Bundles** | `On` | Preview vanilla and dyed bundles. |
| **Show Other Containers** | `On` | Preview non-shulker items with `minecraft:container` data. |
| **Show Slot / Item Count** | `On` | Display occupied count (e.g. `14/27`) in the header. |
| **Show Empty Slots** | `On` | Draw empty slot frames in `Full Grid` view. |
| **Show Stack Counts** | `On` | Display item counts inside preview slots. |

### Appearance
| Setting | Default | Description |
| --- | --- | --- |
| **Color-Matched Window** | `On` | Tint panel background and borders to match the container color. |
| **Custom Background** | `#241B2D` | Custom color used when Color-Matched Window is turned off. |
| **Window Opacity** | `0.94` | Background opacity (`0.30` – `1.00`). |
| **Grid Columns** | `9` | Max columns per row for compact grids and bundles (`3` – `12`). |
| **Hide Vanilla Bundle Grid** | `On` | Hide the built-in bundle tooltip grid when this mod previews it. |

---

## Building from Source

Requires Rust and `cargo-horizon-mod` pinned to Horizon commit `c666da0ce8ba97d5542e9d321d40f9df10455e29`:

```bash
cargo install --locked --git https://github.com/horizon-rust/horizon --rev c666da0ce8ba97d5542e9d321d40f9df10455e29 cargo-horizon-mod
cargo test --lib
cargo horizon-mod build --wasm
cargo horizon-mod check target/horizon-mod/shulkerboxtooltip.hmod
```

The built bundle is written to `target/horizon-mod/shulkerboxtooltip.hmod`.

---

## Project Layout

- `src/lib.rs` — Horizon `Hooks` wiring, live settings, NBT extraction, lock state, and inner-item tooltip dispatch.
- `src/config.rs` — Pure config model, TOML codec, hint formatting, translations, and unit tests.
- `src/container.rs` — Container classification and color palettes for all 17 shulker boxes, 17 bundles, and vanilla containers.
- `src/layout.rs` — Pure stack grouping, count formatting, grid layout, hit-testing, and viewport clamping.
- `src/render.rs` — `DrawContext` rendering for shadowed panels, gradient borders, beveled slots, icons, and hover highlights.
- `.github/workflows/build.yml` — CI workflow with Cargo, tool, and SDK caching plus `.hmod` artifact verification and upload.

---

## Credits & License

- Concept and original mod inspiration: **[ShulkerBoxTooltip](https://modrinth.com/mod/shulkerboxtooltip)** on Modrinth.
- Built for **[Horizon](https://github.com/horizon-rust/horizon)** (Minecraft 26.3 in Rust).
- Released under the [MIT License](LICENSE).