# Architecture

## Overview

This project consists of two independent layers:

```text
+----------------------+
|     sample_game      |
+----------------------+
|        engine        |
+----------------------+
|   terminal system    |
+----------------------+
```

The engine provides infrastructure.

Games provide behavior.

The engine must never depend on a specific game implementation.

---

# Public API Policy

External games should depend on the `orbis_engine` crate root API.

The supported public API is:

* `orbis_engine::run(...)`
* `Game`
* `Context`
* `Frame`
* `InputEvent`
* `ResourceManager`
* `SaveStore` policy, currently provided by `SaveManager`
* `ChunkCache`

Games should not depend directly on internal implementation modules such as `renderer`, `game_loop`, `asset`, or `input`.

`ratatui` and `crossterm` are engine implementation details. Sample games and external games should not use their types directly for engine rendering or input. Games should read input through `Context` and `InputEvent`, and draw through `Frame`.

---

# Core Design

The engine acts as a runtime environment.

Its responsibilities are:

* collect input
* manage application lifecycle
* provide timing information
* manage rendering
* manage resources
* manage persistence infrastructure
* provide reusable utilities

The engine does not know:

* what a player is
* what an enemy is
* what an item is
* what a map is
* what a world is

Those concepts belong to the game layer.

---

# Engine Modules

## app

Coordinates all engine systems.

Responsibilities:

* startup
* shutdown
* engine initialization
* execution of the main loop

---

## game_loop

Executes:

```text
input
→ update
→ render
```

Responsibilities:

* tick management
* frame timing
* application lifecycle

The game loop must not contain game logic.

---

## input

Collects terminal input events.

Responsibilities:

* keyboard events
* terminal resize events
* mouse events (future)

Example:

```rust
InputEvent::Key(...)
InputEvent::Resize(...)
```

The engine does not assign gameplay meaning to events.

Mapping:

```text
Key('w')
    ↓
MoveUp
```

belongs to the game layer.

---

## renderer

Responsible for displaying information.

Responsibilities:

* terminal drawing
* screen refresh
* color handling
* frame presentation

Implementation may use:

* crossterm
* ratatui

The renderer does not know game concepts.

---

## frame

Represents a drawing target.

Games draw onto a frame.

Possible operations:

```rust
draw_text(...)
draw_glyph(...)
draw_panel(...)
draw_widget(...)
```

The frame is the primary rendering interface exposed to games.

---

## ui

Reusable UI infrastructure.

Responsibilities:

* layout management
* panels
* windows
* status bars
* logs

Implementation may delegate to ratatui.

The engine provides UI building blocks.

Games decide what is displayed.

---

## resource

Provides access to loaded assets.

Responsibilities:

* resource registration
* lookup by id
* caching

The engine does not interpret resource meaning.

Example:

```text
resource.get("enemy.goblin")
```

Interpretation belongs to the game.

---

## asset

Loads files from disk.

Responsibilities:

* file discovery
* deserialization
* validation

Supported formats:

* TOML
* RON
* JSON

At least one format must be implemented initially.

---

## save

Persistence infrastructure.

Responsibilities:

* reading save files
* writing save files
* save slot management

The engine stores data.

The game decides what data should be stored.

---

## time

Provides timing information.

Responsibilities:

* tick counter
* frame delta
* elapsed runtime

---

## chunk_cache

Generic coordinate-based cache.

Purpose:

```text
coordinate
    ↓
generated value
```

The engine only provides caching.

Generation logic belongs to the game.

Example:

```rust
cache.get_or_generate(coord)
```

The engine never generates terrain itself.

---

# Game Interface

Games interact with the engine through a trait.

Example:

```rust
trait Game {
    fn init(&mut self, context: &mut Context) {}
    fn update(&mut self, context: &mut Context) {}
    fn render(&mut self, context: &mut Context, frame: &mut Frame) {}
    fn shutdown(&mut self, context: &mut Context) {}
}
```

The engine owns lifecycle order.

Games own behavior.

Input is available through `Context::input_events()`.

Games request shutdown through `Context::quit()`.

Games draw only through `Frame`.

---

# Context

The engine exposes a Context object.

Responsibilities:

* expose lifecycle state
* expose tick count
* expose input events for the current update
* accept shutdown requests

Resources, assets, saves, and caches are explicit engine services that games own and compose as needed.

---

# Dependency Rules

Allowed:

```text
sample_game
    ↓
engine
```

Forbidden:

```text
engine
    ↓
sample_game
```

Engine code must never depend on game code.

---

# Resource Philosophy

Resources are definitions.

Examples:

```text
enemy definition
item definition
terrain definition
ui definition
```

Runtime objects are separate.

Definitions:

```text
Goblin
```

Runtime instances:

```text
Goblin at (10,5)
HP = 4
```

The engine should encourage this separation.

---

# Testing Strategy

Engine tests:

* renderer infrastructure
* resource loading
* asset parsing
* chunk cache behavior
* timing utilities

Game tests:

* world generation
* gameplay rules
* input mapping
* combat logic

Engine tests must not depend on sample game logic.

---

# Future Extensions

Potential future additions:

* ECS integration
* scripting support
* networking
* audio
* plugin system
* multiple rendering backends

These features should not influence the initial architecture.

The MVP should remain small and easy to understand.
