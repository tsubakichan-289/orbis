//! Reusable runtime infrastructure for terminal games.

mod app;
mod asset;
mod chunk_cache;
mod context;
mod frame;
mod game;
mod game_loop;
mod input;
mod renderer;
mod resource;
mod save;
mod ui;

pub use app::run;
pub use asset::{AssetError, AssetFile, AssetLoader};
pub use chunk_cache::{ChunkCache, ChunkCoord};
pub use context::Context;
pub use frame::{Frame, Rect};
pub use game::Game;
pub use input::{InputEvent, KeyCode, KeyEvent, KeyModifiers};
pub use resource::{ResourceError, ResourceId, ResourceManager};
pub use save::{SaveError, SaveManager, SaveSlot};
pub use ui::{Layout, MessageLog, Panel, StatusBar};
