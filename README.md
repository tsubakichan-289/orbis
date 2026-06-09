# Orbis

Orbis is a Rust-based TUI/CUI game engine workspace.

## Structure

```text
engine/       Reusable engine infrastructure
sample_game/  Minimal game crate demonstrating engine usage
assets/       Sample assets loaded from disk
docs/         Architecture and roadmap documents
```

The engine crate must not depend on the sample game crate.

## Documentation

* [Architecture](docs/architecture.md)
* [Roadmap](docs/roadmap.md)
* [Implementation Status](docs/status.md)
* [Engine Usage](docs/usage.md)

## Run

```sh
cargo run
```

The default workspace binary runs the sample game through the engine lifecycle.
The sample game renders a minimal playable map with a player, status panel, and message log.
It loads its display text from `assets/sample_game.toml` and accesses it through the engine resource manager.
It also writes and restores a small sample save in `saves/sample.toml`.
It demonstrates the generic chunk cache with a generated sample chunk.
The sample world is generated deterministically from the seed in `assets/sample_game.toml`.
