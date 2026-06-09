use std::{
    io::{self, IsTerminal},
    time::Duration,
};

use orbis_engine::{
    AssetLoader, ChunkCache, ChunkCoord, Context, Frame, Game, InputEvent, KeyCode, Layout,
    MessageLog, Panel, Rect, ResourceManager, SaveManager, StatusBar,
};
use serde::{Deserialize, Serialize};

const CHUNK_SIZE: i32 = 16;

#[derive(Debug, Deserialize)]
struct SampleConfig {
    title: String,
    status: String,
    messages: Vec<String>,
    world_seed: u64,
}

struct SampleGame {
    resources: ResourceManager<SampleConfig>,
    save_manager: SaveManager,
    save: SampleSave,
    player: Position,
    chunks: ChunkCache<SampleChunk>,
    messages: Vec<String>,
    interactive: bool,
}

#[derive(Debug)]
struct SampleChunk {
    coord: ChunkCoord,
    tiles: Vec<Tile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Floor,
    Wall,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
struct SampleSave {
    restored_runs: u64,
    player_x: i32,
    player_y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Position {
    x: i32,
    y: i32,
}

impl Position {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Game for SampleGame {
    fn update(&mut self, context: &mut Context) {
        if !self.interactive {
            context.quit();
            return;
        }

        if context.input_events().is_empty() {
            std::thread::sleep(Duration::from_millis(16));
        }

        let input_events = context.input_events().to_vec();
        for event in input_events {
            match event {
                InputEvent::Key(key) => match key.code {
                    KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => {
                        self.push_message("quit requested");
                        context.quit();
                    }
                    KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                        self.try_move(Direction::Up)
                    }
                    KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                        self.try_move(Direction::Down)
                    }
                    KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                        self.try_move(Direction::Left)
                    }
                    KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                        self.try_move(Direction::Right)
                    }
                    _ => {}
                },
                InputEvent::Resize { .. } => self.push_message("terminal resized"),
            }
        }
    }

    fn render(&mut self, _context: &mut Context, frame: &mut Frame) {
        let config = self
            .resources
            .require("sample.config")
            .expect("sample config resource should exist");
        let title = config.title.clone();
        let status_text = config.status.clone();
        let config_messages = config.messages.clone();
        let world_seed = config.world_seed;
        let active_chunk = chunk_coord_for(self.player);

        let area = Rect::new(0, 0, 56, 12);
        let (content, status) = Layout::with_status_bar(area);
        let (main, side) = Layout::with_right_panel(content, 20);
        let side_rows = side.split_vertical(&[4, side.height.saturating_sub(4)]);

        let main_panel = Panel::new(main).title(title.as_str());
        let status_panel = Panel::new(side_rows[0]).title("Status");
        let log_panel = Panel::new(side_rows[1]).title("Log");

        main_panel.render(frame);
        status_panel.render(frame);
        log_panel.render(frame);

        self.draw_world(frame, main_panel.inner_area(), world_seed);
        self.draw_status(frame, status_panel.inner_area(), world_seed, active_chunk);

        MessageLog::new(
            log_panel.inner_area(),
            config_messages
                .iter()
                .map(String::as_str)
                .chain(self.messages.iter().map(String::as_str)),
        )
        .render(frame);
        StatusBar::new(
            status,
            format!("{} | q quit | wasd/arrows move", status_text),
        )
        .render(frame);
    }

    fn shutdown(&mut self, _context: &mut Context) {
        self.save.player_x = self.player.x;
        self.save.player_y = self.player.y;
        self.save_manager
            .save("sample", &self.save)
            .expect("sample save should write");
    }
}

impl SampleGame {
    fn try_move(&mut self, direction: Direction) {
        let next = match direction {
            Direction::Up => Position::new(self.player.x, self.player.y - 1),
            Direction::Down => Position::new(self.player.x, self.player.y + 1),
            Direction::Left => Position::new(self.player.x - 1, self.player.y),
            Direction::Right => Position::new(self.player.x + 1, self.player.y),
        };

        let seed = self
            .resources
            .require("sample.config")
            .expect("sample config resource should exist")
            .world_seed;

        if is_walkable(seed, next) {
            self.player = next;
            self.push_message(format!("moved to {},{}", self.player.x, self.player.y));
        } else {
            self.push_message("blocked");
        }
    }

    fn draw_world(&mut self, frame: &mut Frame, area: Rect, seed: u64) {
        let origin = Position::new(
            self.player.x - i32::from(area.width) / 2,
            self.player.y - i32::from(area.height) / 2,
        );

        for row in 0..area.height {
            let y = area.y.saturating_add(row);

            for column in 0..area.width {
                let x = area.x.saturating_add(column);
                let world_position =
                    Position::new(origin.x + i32::from(column), origin.y + i32::from(row));
                frame.draw_glyph(x, y, tile_glyph(self.tile_at(seed, world_position)));
            }
        }

        frame.draw_glyph(
            area.x.saturating_add(area.width / 2),
            area.y.saturating_add(area.height / 2),
            '@',
        );
    }

    fn draw_status(&self, frame: &mut Frame, area: Rect, seed: u64, chunk_coord: ChunkCoord) {
        frame.draw_text(
            area.x,
            area.y,
            format!("pos {},{}", self.player.x, self.player.y),
        );
        frame.draw_text(
            area.x,
            area.y.saturating_add(1),
            format!("runs {}", self.save.restored_runs),
        );
        frame.draw_text(area.x, area.y.saturating_add(2), format!("seed {seed}"));
        frame.draw_text(
            area.x,
            area.y.saturating_add(3),
            format!("chunk {},{}", chunk_coord.x, chunk_coord.y),
        );
    }

    fn push_message(&mut self, message: impl Into<String>) {
        self.messages.push(message.into());
        const MAX_MESSAGES: usize = 32;
        if self.messages.len() > MAX_MESSAGES {
            self.messages.remove(0);
        }
    }
    fn tile_at(&mut self, seed: u64, position: Position) -> Tile {
        let chunk_coord = chunk_coord_for(position);
        let local = local_position(position);
        let chunk = self
            .chunks
            .get_or_generate(chunk_coord, |coord| generate_chunk(seed, coord));

        chunk.tile_at(local.x, local.y)
    }
}

impl SampleChunk {
    fn tile_at(&self, x: i32, y: i32) -> Tile {
        debug_assert_eq!(
            self.coord,
            chunk_coord_for(Position::new(
                self.coord.x * CHUNK_SIZE + x,
                self.coord.y * CHUNK_SIZE + y
            ))
        );
        self.tiles[tile_index(x, y)]
    }
}

fn is_walkable(seed: u64, position: Position) -> bool {
    tile_at(seed, position) == Tile::Floor
}

fn generate_chunk(seed: u64, coord: ChunkCoord) -> SampleChunk {
    let mut tiles = Vec::with_capacity(usize::try_from(CHUNK_SIZE * CHUNK_SIZE).expect("size"));

    for y in 0..CHUNK_SIZE {
        for x in 0..CHUNK_SIZE {
            let world = Position::new(coord.x * CHUNK_SIZE + x, coord.y * CHUNK_SIZE + y);
            tiles.push(tile_at(seed, world));
        }
    }

    SampleChunk { coord, tiles }
}

fn tile_at(seed: u64, position: Position) -> Tile {
    if position == Position::new(1, 1) {
        return Tile::Floor;
    }

    let value = coordinate_hash(seed, position.x, position.y);
    if value % 11 < 3 {
        Tile::Wall
    } else {
        Tile::Floor
    }
}

fn coordinate_hash(seed: u64, x: i32, y: i32) -> u64 {
    let mut value = seed
        ^ ((x as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        ^ ((y as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9));
    value ^= value >> 30;
    value = value.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

fn chunk_coord_for(position: Position) -> ChunkCoord {
    ChunkCoord::new(
        position.x.div_euclid(CHUNK_SIZE),
        position.y.div_euclid(CHUNK_SIZE),
    )
}

fn local_position(position: Position) -> Position {
    Position::new(
        position.x.rem_euclid(CHUNK_SIZE),
        position.y.rem_euclid(CHUNK_SIZE),
    )
}

fn tile_index(x: i32, y: i32) -> usize {
    usize::try_from(y * CHUNK_SIZE + x).expect("local tile index")
}

fn tile_glyph(tile: Tile) -> char {
    match tile {
        Tile::Floor => '.',
        Tile::Wall => '#',
    }
}

fn main() {
    let config: SampleConfig = AssetLoader::new("assets")
        .load_toml("sample_game.toml")
        .expect("sample game asset should load");
    let mut resources: ResourceManager<SampleConfig> = ResourceManager::new();
    resources.register("sample.config", config);

    let save_manager = SaveManager::new("saves");
    let mut save = save_manager.load("sample").unwrap_or(SampleSave {
        restored_runs: 0,
        player_x: 1,
        player_y: 1,
    });
    save.restored_runs += 1;
    let world_seed = resources
        .require("sample.config")
        .expect("sample config resource should exist")
        .world_seed;
    let player = if is_walkable(world_seed, Position::new(save.player_x, save.player_y)) {
        Position::new(save.player_x, save.player_y)
    } else {
        Position::new(1, 1)
    };

    orbis_engine::run(SampleGame {
        resources,
        save_manager,
        save,
        player,
        chunks: ChunkCache::new(),
        messages: vec!["save restored".to_string()],
        interactive: io::stdin().is_terminal(),
    })
    .expect("sample game should run");
}

#[cfg(test)]
mod tests {
    use super::{
        Direction, Position, SampleConfig, SampleGame, SampleSave, Tile, chunk_coord_for,
        generate_chunk, is_walkable, tile_at,
    };
    use orbis_engine::{ChunkCache, ResourceManager, SaveManager};

    #[test]
    fn player_can_move_on_floor_tiles() {
        let mut game = sample_game_at(Position::new(1, 1), 1);

        game.try_move(Direction::Right);

        assert_eq!(game.player, Position::new(2, 1));
    }

    #[test]
    fn player_cannot_move_into_walls() {
        let wall = first_wall_next_to_spawn(2);
        let mut game = sample_game_at(Position::new(wall.x - 1, wall.y), 2);

        game.try_move(Direction::Right);

        assert_eq!(game.player, Position::new(wall.x - 1, wall.y));
        assert_eq!(game.messages.last().map(String::as_str), Some("blocked"));
    }

    #[test]
    fn generated_world_is_deterministic_for_same_seed() {
        let first = generate_chunk(42, chunk_coord_for(Position::new(0, 0)));
        let second = generate_chunk(42, chunk_coord_for(Position::new(0, 0)));

        assert_eq!(first.tiles, second.tiles);
    }

    #[test]
    fn different_seeds_can_generate_different_tiles() {
        let position = Position::new(4, 7);

        assert_ne!(tile_at(1, position), tile_at(2, position));
    }

    #[test]
    fn generation_is_game_owned() {
        assert!(is_walkable(42, Position::new(1, 1)));
        assert_eq!(tile_at(42, Position::new(1, 1)), Tile::Floor);
    }

    fn sample_game_at(player: Position, seed: u64) -> SampleGame {
        let mut resources = ResourceManager::new();
        resources.register(
            "sample.config",
            SampleConfig {
                title: "Test".to_string(),
                status: "Test".to_string(),
                messages: Vec::new(),
                world_seed: seed,
            },
        );

        SampleGame {
            resources,
            save_manager: SaveManager::new(std::env::temp_dir()),
            save: SampleSave {
                restored_runs: 1,
                player_x: player.x,
                player_y: player.y,
            },
            player,
            chunks: ChunkCache::new(),
            messages: Vec::new(),
            interactive: false,
        }
    }

    fn first_wall_next_to_spawn(seed: u64) -> Position {
        for y in 1..16 {
            for x in 2..16 {
                let wall = Position::new(x, y);
                let left = Position::new(x - 1, y);
                if tile_at(seed, wall) == Tile::Wall && tile_at(seed, left) == Tile::Floor {
                    return wall;
                }
            }
        }

        panic!("test seed should produce a reachable wall");
    }
}
