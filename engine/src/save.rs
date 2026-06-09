//! Save/load infrastructure.

use std::{
    fmt, fs,
    path::{Path, PathBuf},
};

use serde::{Serialize, de::DeserializeOwned};
use thiserror::Error;

/// A named save slot.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SaveSlot(String);

impl SaveSlot {
    /// Creates a save slot name.
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    /// Returns the slot name.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn file_name(&self) -> String {
        format!("{}.toml", sanitize_slot_name(&self.0))
    }
}

impl From<&str> for SaveSlot {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for SaveSlot {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl fmt::Display for SaveSlot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Errors produced while saving or loading.
#[derive(Debug, Error)]
pub enum SaveError {
    #[error("failed to read save path `{path}`")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to write save path `{path}`")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse save file `{path}`")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("failed to serialize save slot `{slot}`")]
    Serialize {
        slot: SaveSlot,
        #[source]
        source: toml::ser::Error,
    },
}

/// Reads and writes save files under a root directory.
#[derive(Debug, Clone)]
pub struct SaveManager {
    root: PathBuf,
}

impl SaveManager {
    /// Creates a save manager rooted at the provided directory.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Returns the save root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Returns the filesystem path for a slot.
    pub fn slot_path(&self, slot: impl Into<SaveSlot>) -> PathBuf {
        self.root.join(slot.into().file_name())
    }

    /// Saves game-owned data into a slot.
    pub fn save<T>(&self, slot: impl Into<SaveSlot>, data: &T) -> Result<(), SaveError>
    where
        T: Serialize,
    {
        let slot = slot.into();
        let path = self.root.join(slot.file_name());
        let contents =
            toml::to_string_pretty(data).map_err(|source| SaveError::Serialize { slot, source })?;

        fs::create_dir_all(&self.root).map_err(|source| SaveError::Write {
            path: self.root.clone(),
            source,
        })?;
        fs::write(&path, contents).map_err(|source| SaveError::Write { path, source })
    }

    /// Loads game-owned data from a slot.
    pub fn load<T>(&self, slot: impl Into<SaveSlot>) -> Result<T, SaveError>
    where
        T: DeserializeOwned,
    {
        let path = self.slot_path(slot);
        let contents = fs::read_to_string(&path).map_err(|source| SaveError::Read {
            path: path.clone(),
            source,
        })?;

        toml::from_str(&contents).map_err(|source| SaveError::Parse { path, source })
    }

    /// Returns true when a slot save file exists.
    pub fn exists(&self, slot: impl Into<SaveSlot>) -> bool {
        self.slot_path(slot).is_file()
    }

    /// Lists existing save slots.
    pub fn list_slots(&self) -> Result<Vec<SaveSlot>, SaveError> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }

        let entries = fs::read_dir(&self.root).map_err(|source| SaveError::Read {
            path: self.root.clone(),
            source,
        })?;
        let mut slots = Vec::new();

        for entry in entries {
            let entry = entry.map_err(|source| SaveError::Read {
                path: self.root.clone(),
                source,
            })?;
            let path = entry.path();
            if path.extension().and_then(|extension| extension.to_str()) == Some("toml") {
                if let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) {
                    slots.push(SaveSlot::new(stem.to_string()));
                }
            }
        }

        slots.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        Ok(slots)
    }
}

fn sanitize_slot_name(name: &str) -> String {
    let sanitized: String = name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect();

    if sanitized.is_empty() {
        "slot".to_string()
    } else {
        sanitized
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    use serde::{Deserialize, Serialize};

    use super::{SaveManager, SaveSlot};

    #[derive(Debug, Deserialize, PartialEq, Eq, Serialize)]
    struct TestSave {
        tick: u64,
        label: String,
    }

    #[test]
    fn saves_and_loads_game_owned_data() {
        let root = temp_save_root("roundtrip");
        let manager = SaveManager::new(&root);
        let save = TestSave {
            tick: 3,
            label: "sample".to_string(),
        };

        manager.save("slot_1", &save).expect("save data");
        let loaded: TestSave = manager.load("slot_1").expect("load data");

        assert_eq!(loaded, save);
        assert!(manager.exists("slot_1"));

        fs::remove_dir_all(root).expect("remove temp save directory");
    }

    #[test]
    fn lists_existing_save_slots() {
        let root = temp_save_root("list");
        let manager = SaveManager::new(&root);

        manager
            .save(
                "b",
                &TestSave {
                    tick: 1,
                    label: "b".to_string(),
                },
            )
            .expect("save b");
        manager
            .save(
                "a",
                &TestSave {
                    tick: 2,
                    label: "a".to_string(),
                },
            )
            .expect("save a");
        fs::write(root.join("ignored.txt"), "ignored").expect("write ignored file");

        assert_eq!(
            manager.list_slots().expect("list slots"),
            [SaveSlot::new("a"), SaveSlot::new("b")]
        );

        fs::remove_dir_all(root).expect("remove temp save directory");
    }

    #[test]
    fn sanitizes_slot_names_for_file_paths() {
        let manager = SaveManager::new("saves");

        assert_eq!(
            manager.slot_path("slot one/primary"),
            std::path::PathBuf::from("saves/slot_one_primary.toml")
        );
    }

    #[test]
    fn reports_missing_save_file() {
        let root = temp_save_root("missing");
        let manager = SaveManager::new(&root);

        let error = manager
            .load::<TestSave>("missing")
            .expect_err("missing save should fail");

        assert!(error.to_string().contains("missing.toml"));
    }

    fn temp_save_root(name: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock before unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("orbis_save_{name}_{unique}"))
    }
}
