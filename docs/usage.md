# Engine Usage

This document shows how to build a game on top of the engine.

The sample game in `sample_game/` is the reference implementation.

## Architecture Overview

The workspace is split into:

```text
engine/       reusable runtime and infrastructure
sample_game/  example game implementation
assets/       data loaded by games
saves/        runtime save files
```

Dependency direction is one-way:

```text
sample_game -> engine
```

The engine must not depend on game code.

Engine responsibilities include lifecycle, input collection, rendering infrastructure, UI helpers, asset loading, resource storage, save/load, and generic chunk caching.

Game responsibilities include player logic, input mappings, maps, terrain, world generation, movement rules, combat, and save data schema.

## Public API

Game crates should use the public API re-exported from `orbis_engine`.

Use these APIs directly:

* `orbis_engine::run(...)`
* `Game`
* `Context`
* `Frame`
* `InputEvent`
* `ResourceManager`
* `SaveStore` policy, currently provided by `SaveManager`
* `ChunkCache`

Do not depend directly on internal engine modules such as `renderer`, `game_loop`, `asset`, or `input`. Those modules are implementation details and may change as the engine evolves.

`ratatui` and `crossterm` are also engine internals. External games and `sample_game` should not use their types directly for rendering or input. Read input from `Context::input_events()` as `InputEvent` values, and render through `Frame`.

## Minimal Example

The repository includes a minimal external-style game example at `examples/minimal_game.rs`.

Run it with:

```text
cargo run --example minimal_game
```

The example uses the crate root public API and does not depend on internal modules such as `renderer`, `game_loop`, `asset`, or `input`.

## Creating A New Game

Create a binary crate that depends on `orbis_engine`.

Implement `Game`:

```rust
use orbis_engine::{Context, Frame, Game};

struct MyGame;

impl Game for MyGame {
    fn init(&mut self, _context: &mut Context) {}

    fn update(&mut self, context: &mut Context) {
        for event in context.input_events() {
            // Map raw engine input to game actions here.
        }
    }

    fn render(&mut self, _context: &mut Context, frame: &mut Frame) {
        frame.draw_text(0, 0, "Hello");
    }

    fn shutdown(&mut self, _context: &mut Context) {}
}

fn main() {
    orbis_engine::run(MyGame).expect("game should run");
}
```

The game maps input events to actions. The engine intentionally does not know actions such as move, attack, open menu, or quit.

## Input Usage

Read input during `update`:

```rust
use orbis_engine::{Context, InputEvent, KeyCode};

fn handle_input(context: &mut Context) {
    let events = context.input_events().to_vec();

    for event in events {
        if let InputEvent::Key(key) = event {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => context.quit(),
                KeyCode::Up => {}
                KeyCode::Down => {}
                _ => {}
            }
        }
    }
}
```

The engine exposes keyboard and resize events. Gameplay meaning belongs to the game.

## Rendering Usage

Games draw through `Frame`.

```rust
use orbis_engine::{Frame, Rect};

fn draw(frame: &mut Frame) {
    frame.draw_panel(Rect::new(0, 0, 30, 5), Some("Status"));
    frame.draw_text(2, 1, "HP 10");
    frame.draw_glyph(2, 2, '@');
}
```

The renderer uses Ratatui internally, but games do not need Ratatui types.

## UI Usage

Use UI helpers for common terminal layouts:

```rust
use orbis_engine::{Frame, Layout, MessageLog, Panel, Rect, StatusBar};

fn draw_ui(frame: &mut Frame) {
    let area = Rect::new(0, 0, 60, 20);
    let (content, status) = Layout::with_status_bar(area);
    let (main, side) = Layout::with_right_panel(content, 20);

    let main_panel = Panel::new(main).title("Map");
    let log_panel = Panel::new(side).title("Log");

    main_panel.render(frame);
    log_panel.render(frame);

    MessageLog::new(log_panel.inner_area(), ["ready", "moved"]).render(frame);
    StatusBar::new(status, "q quit").render(frame);
}
```

UI helpers are reusable engine building blocks. Games decide what text and state are displayed.

## Asset Definitions

Assets are loaded from disk by `AssetLoader`.

Supported format today: TOML.

Example asset:

```toml
title = "My Game"
world_seed = 42
messages = ["loaded"]
```

Game-owned schema:

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct GameConfig {
    title: String,
    world_seed: u64,
    messages: Vec<String>,
}
```

Loading:

```rust
use orbis_engine::AssetLoader;

let config: GameConfig = AssetLoader::new("assets")
    .load_toml("game.toml")
    .expect("asset should load");
```

The engine loads and parses. The game defines what the data means.

## Resource Usage

Use `ResourceManager<T>` to store loaded definitions by id:

```rust
use orbis_engine::ResourceManager;

let mut resources = ResourceManager::new();
resources.register("game.config", config);

let config = resources
    .require("game.config")
    .expect("config resource should exist");
```

Resource ids are strings. The engine does not interpret ids.

## Save/Load Usage

The engine stores game-owned data.

The game defines the save schema:

```rust
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
struct GameSave {
    player_x: i32,
    player_y: i32,
}
```

Save and load:

```rust
use orbis_engine::SaveManager;

let saves = SaveManager::new("saves");

let save = saves.load("slot_1").unwrap_or(GameSave {
    player_x: 0,
    player_y: 0,
});

saves.save("slot_1", &save).expect("save should write");
```

Slots map to TOML files under the save directory.

## Chunk Cache Usage

Use `ChunkCache<T>` for coordinate-based lazy generation:

```rust
use orbis_engine::{ChunkCache, ChunkCoord};

struct GeneratedChunk {
    label: String,
}

let mut cache = ChunkCache::new();
let chunk = cache.get_or_generate(ChunkCoord::new(0, 0), |coord| {
    GeneratedChunk {
        label: format!("{},{}", coord.x, coord.y),
    }
});
```

Generation logic belongs to the game. The engine only caches values by coordinate.

## Testing Guidance

Engine tests should cover reusable infrastructure:

* input conversion
* frame command collection
* asset loading
* resource lookup
* save/load round trips
* chunk cache behavior

Game tests should cover game rules:

* input mapping
* movement
* collision
* world generation
* save data migration

Do not make engine tests depend on sample game behavior.
