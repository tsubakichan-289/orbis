# Roadmap

This document defines the implementation order of the project.

The goal is to build a usable engine first.

Features should only be added when earlier phases are complete.

---

# Phase 1: Project Bootstrap

Goal:

Create a runnable application.

Requirements:

* Cargo workspace is configured
* engine module exists
* sample_game module exists
* application starts successfully
* application exits cleanly

Deliverables:

```text
cargo run
```

launches and exits without errors.

Success Criteria:

* project compiles
* project structure is established
* CI/tests can be added later

---

# Phase 2: Core Engine Runtime

Goal:

Create the minimal game execution model.

Requirements:

* Game trait
* Context object
* Engine startup
* Main loop

Execution flow:

```text
init
→ update
→ render
→ shutdown
```

Success Criteria:

A minimal game can be executed through the engine.

---

# Phase 3: Input System

Goal:

Provide platform-independent input events.

Requirements:

* keyboard events
* resize events

Example:

```rust
InputEvent::Key(...)
InputEvent::Resize(...)
```

The engine must not define gameplay actions.

Success Criteria:

A sample game receives input events.

---

# Phase 4: Renderer

Goal:

Display information in the terminal.

Libraries:

* crossterm
* ratatui

Requirements:

* terminal initialization
* terminal cleanup
* frame presentation

Success Criteria:

A sample game can render text to the screen.

---

# Phase 5: Frame API

Goal:

Create the primary rendering abstraction.

Requirements:

* Frame type
* draw_text
* draw_glyph
* panel rendering
* layout support

The game should draw through Frame.

The game should not directly access terminal APIs.

Success Criteria:

A sample game renders entirely through Frame.

---

# Phase 6: UI Infrastructure

Goal:

Provide reusable UI building blocks.

Requirements:

* panels
* status area
* message log area
* layout helpers

Implementation may use ratatui internally.

Success Criteria:

Complex screen layouts can be created without touching terminal APIs.

---

# Phase 7: Asset System

Goal:

Load resources from disk.

Requirements:

* asset discovery
* parsing
* error reporting

Supported format:

Choose one:

* TOML
* RON
* JSON

Success Criteria:

Resources can be loaded from assets/.

---

# Phase 8: Resource Manager

Goal:

Manage loaded resources.

Requirements:

* registration
* lookup
* caching

Example:

```text
resource id
    ↓
resource definition
```

Success Criteria:

The sample game can access definitions by id.

---

# Phase 9: Save/Load Infrastructure

Goal:

Provide persistence support.

Requirements:

* save files
* load files
* slot support

The engine stores data.

The game defines what data is stored.

Success Criteria:

The sample game can save and restore state.

---

# Phase 10: Generic Chunk Cache

Goal:

Provide reusable coordinate-based caching.

Requirements:

* coordinate keys
* lazy generation
* cache lookup

The cache must not know terrain or world concepts.

Success Criteria:

The sample game can cache generated chunks.

---

# Phase 11: Sample Game MVP

Goal:

Demonstrate real engine usage.

Requirements:

* player entity
* simple map
* movement
* status panel
* message log

The sample game exists solely as an example.

Success Criteria:

The engine can be demonstrated end-to-end.

---

# Phase 12: Procedural World Example

Goal:

Demonstrate deterministic generation.

Requirements:

* world seed
* chunk generation
* coordinate-based generation

Optional:

* noise crate
* perlin noise

This is a game feature.

It must remain outside the engine.

Success Criteria:

The same seed always produces the same world.

---

# Phase 13: Documentation

Goal:

Document engine usage.

Requirements:

* architecture overview
* creating a new game
* asset definitions
* save/load usage
* rendering usage

Success Criteria:

A new developer can build a game using the engine.

---

# Deferred Features

The following are explicitly out of scope for the MVP:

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

These features may be considered after the MVP is stable.

---

# Definition of MVP Completion

The MVP is considered complete when:

* a game can run through the engine
* input is received
* rendering works
* resources load correctly
* saves work
* chunk caching works
* the sample game demonstrates all major systems

At that point, new functionality may be evaluated.
