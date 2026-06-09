# Implementation Status

This document records what is implemented now.

The roadmap remains the planning document. This file is the current status snapshot.

## Phase Status

| Phase | Name | Status | Notes |
|---|---|---|---|
| 1 | Project Bootstrap | Implemented | Workspace, `engine`, `sample_game`, `examples/minimal_game.rs`, `cargo run`, and `cargo run --example minimal_game` are in place. |
| 2 | Core Engine Runtime | Implemented | `Game`, `Context`, startup, lifecycle, and main loop are implemented. |
| 3 | Input System | Implemented | Keyboard and resize events are exposed as engine input events. |
| 4 | Renderer | Implemented | Terminal lifecycle and frame presentation are implemented with Crossterm and Ratatui. |
| 5 | Frame API | Implemented | `Frame`, draw commands, text, glyph, panel, and basic layout support are implemented. |
| 6 | UI Infrastructure | Implemented | Panels, status bars, message logs, and layout helpers are implemented. |
| 7 | Asset System | Implemented | TOML asset discovery, parsing, and error reporting are implemented. |
| 8 | Resource Manager | Implemented | Generic resource registration, lookup, and replacement caching are implemented. |
| 9 | Save/Load Infrastructure | Implemented | TOML save files, load files, and save slots are implemented. |
| 10 | Generic Chunk Cache | Implemented | Coordinate keys, lazy generation, lookup, mutation, and removal are implemented. |
| 11 | Sample Game MVP | Implemented | The sample game has a player, movement, generated map view, status panel, and message log. |
| 12 | Procedural World Example | Implemented | Deterministic seed-based chunk generation is implemented in `sample_game`. |
| 13 | Documentation | Implemented | Architecture, roadmap, usage, status, and minimal example documentation exist. |

## Implemented Engine Modules

| Module | File | Summary |
|---|---|---|
| app | `engine/src/app.rs` | Engine entry point. |
| game_loop | `engine/src/game_loop.rs` | Lifecycle loop: input, update, render, shutdown. |
| game | `engine/src/game.rs` | `Game` trait. |
| context | `engine/src/context.rs` | Runtime state, tick count, input events, quit request. |
| input | `engine/src/input.rs` | Crossterm input conversion to engine events. |
| renderer | `engine/src/renderer.rs` | Ratatui-backed terminal renderer. |
| frame | `engine/src/frame.rs` | Draw command collection and frame API. |
| ui | `engine/src/ui.rs` | Reusable panels, status bar, message log, and layout helpers. |
| asset | `engine/src/asset.rs` | TOML asset loading and discovery. |
| resource | `engine/src/resource.rs` | Generic resource manager. |
| save | `engine/src/save.rs` | TOML save/load and slots. |
| chunk_cache | `engine/src/chunk_cache.rs` | Generic coordinate-based cache. |

## Implemented Sample Game Features

The sample game demonstrates:

* engine lifecycle
* input mapping in the game layer
* movement and collision rules in the game layer
* rendering through `Frame`
* UI helpers
* TOML asset loading
* resource lookup by id
* save/load through a save slot
* generic chunk caching
* deterministic procedural generation from a seed

## Implemented Examples

The repository includes `examples/minimal_game.rs`.

The minimal game demonstrates:

* startup through `orbis_engine::run(...)`
* implementation of `Game`
* update logic using `Context` and `InputEvent`
* rendering through `Frame`
* shutdown by pressing `q`
* no direct dependency on `renderer`, `game_loop`, `asset`, or `input`

`cargo run --example minimal_game` has been verified successfully. This confirms that a minimal game can run through the public API without depending on `sample_game`.

## Known Minimal Implementations

These are implemented, but intentionally small:

* Timing is limited to a tick counter. There is no frame delta API yet.
* Renderer supports the current draw commands only.
* Layout helpers are fixed/simple, not a full constraint system.
* Asset loading supports TOML only.
* Save/load supports TOML only.
* Resource management is generic per value type, not a heterogeneous registry.
* Chunk cache has no eviction policy.
* The sample game is a demonstration, not a full game.

## Not Implemented

The following are not implemented:

* ECS
* scripting
* networking
* multiplayer
* plugin systems
* audio
* hot reload
* mod support
* multiple rendering backends
* GPU acceleration
* save versioning and migration
* terminal-size-aware dynamic layout
* advanced styling/theme system
* mouse input handling
* frame delta / fixed timestep runtime
* noise crate integration

## Current Verification

Expected checks:

```sh
cargo test --workspace
cargo run
cargo run --example minimal_game
```

Current test coverage includes engine infrastructure tests and sample game rule/generation tests.

Current runtime verification includes the sample game and the minimal public API example.
