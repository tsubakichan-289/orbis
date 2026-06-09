//! Asset discovery and loading.

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::de::DeserializeOwned;
use thiserror::Error;

/// Errors produced while discovering or loading assets.
#[derive(Debug, Error)]
pub enum AssetError {
    #[error("failed to read asset path `{path}`")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse TOML asset `{path}`")]
    ParseToml {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
}

/// A discovered asset file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetFile {
    path: PathBuf,
}

impl AssetFile {
    /// Returns the asset path.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Loads assets from a root directory.
#[derive(Debug, Clone)]
pub struct AssetLoader {
    root: PathBuf,
}

impl AssetLoader {
    /// Creates an asset loader rooted at the provided directory.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Returns the root asset directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Discovers supported asset files under the root directory.
    pub fn discover(&self) -> Result<Vec<AssetFile>, AssetError> {
        let mut files = Vec::new();
        self.discover_in(&self.root, &mut files)?;
        files.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(files)
    }

    /// Loads and parses a TOML asset relative to the root directory.
    pub fn load_toml<T>(&self, relative_path: impl AsRef<Path>) -> Result<T, AssetError>
    where
        T: DeserializeOwned,
    {
        let path = self.root.join(relative_path);
        let contents = fs::read_to_string(&path).map_err(|source| AssetError::Read {
            path: path.clone(),
            source,
        })?;

        toml::from_str(&contents).map_err(|source| AssetError::ParseToml { path, source })
    }

    fn discover_in(&self, path: &Path, files: &mut Vec<AssetFile>) -> Result<(), AssetError> {
        let entries = fs::read_dir(path).map_err(|source| AssetError::Read {
            path: path.to_path_buf(),
            source,
        })?;

        for entry in entries {
            let entry = entry.map_err(|source| AssetError::Read {
                path: path.to_path_buf(),
                source,
            })?;
            let entry_path = entry.path();
            let metadata = entry.metadata().map_err(|source| AssetError::Read {
                path: entry_path.clone(),
                source,
            })?;

            if metadata.is_dir() {
                self.discover_in(&entry_path, files)?;
            } else if is_supported_asset(&entry_path) {
                files.push(AssetFile { path: entry_path });
            }
        }

        Ok(())
    }
}

fn is_supported_asset(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("toml"))
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    use serde::Deserialize;

    use super::AssetLoader;

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct TestAsset {
        name: String,
        value: u32,
    }

    #[test]
    fn discovers_supported_assets() {
        let root = temp_asset_root("discover");
        fs::create_dir_all(root.join("nested")).expect("create nested asset directory");
        fs::write(root.join("one.toml"), "name = 'one'\nvalue = 1\n").expect("write asset");
        fs::write(
            root.join("nested").join("two.TOML"),
            "name = 'two'\nvalue = 2\n",
        )
        .expect("write nested asset");
        fs::write(root.join("ignored.txt"), "ignored").expect("write ignored file");

        let discovered = AssetLoader::new(&root)
            .discover()
            .expect("discover assets")
            .into_iter()
            .map(|asset| {
                asset
                    .path()
                    .strip_prefix(&root)
                    .expect("asset under root")
                    .to_path_buf()
            })
            .collect::<Vec<_>>();

        assert_eq!(
            discovered,
            [
                std::path::PathBuf::from("nested/two.TOML"),
                std::path::PathBuf::from("one.toml"),
            ]
        );

        fs::remove_dir_all(root).expect("remove temp asset directory");
    }

    #[test]
    fn loads_toml_assets() {
        let root = temp_asset_root("load");
        fs::create_dir_all(&root).expect("create asset directory");
        fs::write(root.join("asset.toml"), "name = 'sample'\nvalue = 7\n").expect("write asset");

        let asset: TestAsset = AssetLoader::new(&root)
            .load_toml("asset.toml")
            .expect("load TOML asset");

        assert_eq!(
            asset,
            TestAsset {
                name: "sample".to_string(),
                value: 7,
            }
        );

        fs::remove_dir_all(root).expect("remove temp asset directory");
    }

    #[test]
    fn reports_parse_errors_with_path() {
        let root = temp_asset_root("parse_error");
        fs::create_dir_all(&root).expect("create asset directory");
        fs::write(root.join("broken.toml"), "name = ").expect("write broken asset");

        let error = AssetLoader::new(&root)
            .load_toml::<TestAsset>("broken.toml")
            .expect_err("broken TOML should fail");

        assert!(error.to_string().contains("broken.toml"));

        fs::remove_dir_all(root).expect("remove temp asset directory");
    }

    fn temp_asset_root(name: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock before unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("orbis_asset_{name}_{unique}"))
    }
}
