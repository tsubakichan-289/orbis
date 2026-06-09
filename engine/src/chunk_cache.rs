//! Generic coordinate-based cache.

use std::collections::HashMap;

/// A coordinate key for cached values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkCoord {
    pub x: i32,
    pub y: i32,
}

impl ChunkCoord {
    /// Creates a coordinate key.
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Caches values by coordinate.
#[derive(Debug, Clone)]
pub struct ChunkCache<T> {
    chunks: HashMap<ChunkCoord, T>,
}

impl<T> ChunkCache<T> {
    /// Creates an empty cache.
    pub fn new() -> Self {
        Self {
            chunks: HashMap::new(),
        }
    }

    /// Inserts or replaces a cached value.
    pub fn insert(&mut self, coord: ChunkCoord, value: T) -> Option<T> {
        self.chunks.insert(coord, value)
    }

    /// Returns a cached value.
    pub fn get(&self, coord: ChunkCoord) -> Option<&T> {
        self.chunks.get(&coord)
    }

    /// Returns a mutable cached value.
    pub fn get_mut(&mut self, coord: ChunkCoord) -> Option<&mut T> {
        self.chunks.get_mut(&coord)
    }

    /// Returns a cached value, generating and caching it on miss.
    pub fn get_or_generate<F>(&mut self, coord: ChunkCoord, generate: F) -> &T
    where
        F: FnOnce(ChunkCoord) -> T,
    {
        self.chunks.entry(coord).or_insert_with(|| generate(coord))
    }

    /// Returns true if a value is cached for this coordinate.
    pub fn contains(&self, coord: ChunkCoord) -> bool {
        self.chunks.contains_key(&coord)
    }

    /// Removes a cached value.
    pub fn remove(&mut self, coord: ChunkCoord) -> Option<T> {
        self.chunks.remove(&coord)
    }

    /// Removes all cached values.
    pub fn clear(&mut self) {
        self.chunks.clear();
    }

    /// Returns the number of cached values.
    pub fn len(&self) -> usize {
        self.chunks.len()
    }

    /// Returns true when the cache is empty.
    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }
}

impl<T> Default for ChunkCache<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::{ChunkCache, ChunkCoord};

    #[test]
    fn caches_values_by_coordinate() {
        let mut cache = ChunkCache::new();
        let coord = ChunkCoord::new(2, -1);

        assert_eq!(cache.insert(coord, "chunk".to_string()), None);

        assert_eq!(cache.get(coord).map(String::as_str), Some("chunk"));
        assert!(cache.contains(coord));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn get_or_generate_only_generates_on_miss() {
        let mut cache = ChunkCache::new();
        let generated = Cell::new(0);
        let coord = ChunkCoord::new(0, 0);

        let first = cache.get_or_generate(coord, |coord| {
            generated.set(generated.get() + 1);
            format!("{},{}", coord.x, coord.y)
        });
        assert_eq!(first, "0,0");

        let second = cache.get_or_generate(coord, |_| {
            generated.set(generated.get() + 1);
            "replacement".to_string()
        });

        assert_eq!(second, "0,0");
        assert_eq!(generated.get(), 1);
    }

    #[test]
    fn supports_mutation_and_removal() {
        let mut cache = ChunkCache::new();
        let coord = ChunkCoord::new(1, 1);

        cache.insert(coord, 1);
        *cache.get_mut(coord).expect("chunk exists") += 1;

        assert_eq!(cache.remove(coord), Some(2));
        assert!(cache.is_empty());
    }
}
