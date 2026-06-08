# AGENTS.md

## Project Goal

This repository contains a Rust-based TUI/CUI game engine.

The engine should provide a reusable runtime environment for terminal games while remaining independent from any particular game genre.

The primary goal is to build a clean and maintainable foundation for multiple games rather than a single game implementation.

## Design Philosophy

The engine is responsible for:

* application lifecycle
* game loop
* input collection
* rendering infrastructure
* UI layout infrastructure
* resource loading
* asset management
* save/load infrastructure
* generic caching utilities

The engine is not responsible for:

* player logic
* enemy logic
* item logic
* terrain logic
* combat systems
* procedural generation rules
* world generation algorithms
* game-specific input mappings

These belong to individual game implementations.

## Architecture

The repository should be organized around two major areas:

* engine
* sample_game

The sample game exists only to demonstrate engine usage.

Engine code must not depend on sample game code.

## Preferred Dependencies

Reuse existing libraries when appropriate.

Preferred libraries include:

* crossterm
* ratatui
* serde
* anyhow
* thiserror
* rand

Avoid reimplementing functionality already provided by mature libraries.

## Development Priorities

Prioritize:

1. correctness
2. simplicity
3. maintainability

Avoid introducing abstractions before they are required by actual use cases.

Prefer concrete implementations first and extract abstractions only when clear boundaries emerge.

## Expected Workflow

When implementing a feature:

1. understand existing architecture
2. implement the smallest working version
3. add tests
4. document public APIs
5. report architectural decisions

## Deliverables

For every significant change, report:

* files added
* files modified
* implementation summary
* tests added
* remaining work
