//! Resource registration, lookup, and caching.

use std::{collections::HashMap, fmt};

use thiserror::Error;

/// A stable identifier for a loaded resource.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourceId(String);

impl ResourceId {
    /// Creates a resource id.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Returns the resource id as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for ResourceId {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for ResourceId {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl fmt::Display for ResourceId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Errors produced while accessing resources.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ResourceError {
    #[error("resource `{id}` was not found")]
    Missing { id: ResourceId },
}

/// Stores loaded resources by id.
#[derive(Debug, Clone)]
pub struct ResourceManager<T> {
    resources: HashMap<ResourceId, T>,
}

impl<T> ResourceManager<T> {
    /// Creates an empty resource manager.
    pub fn new() -> Self {
        Self {
            resources: HashMap::new(),
        }
    }

    /// Registers or replaces a resource.
    pub fn register(&mut self, id: impl Into<ResourceId>, resource: T) -> Option<T> {
        self.resources.insert(id.into(), resource)
    }

    /// Returns a resource by id.
    pub fn get(&self, id: impl Into<ResourceId>) -> Option<&T> {
        self.resources.get(&id.into())
    }

    /// Returns a mutable resource by id.
    pub fn get_mut(&mut self, id: impl Into<ResourceId>) -> Option<&mut T> {
        self.resources.get_mut(&id.into())
    }

    /// Returns a resource by id or an error containing that id.
    pub fn require(&self, id: impl Into<ResourceId>) -> Result<&T, ResourceError> {
        let id = id.into();
        self.resources
            .get(&id)
            .ok_or_else(|| ResourceError::Missing { id })
    }

    /// Returns true if a resource exists.
    pub fn contains(&self, id: impl Into<ResourceId>) -> bool {
        self.resources.contains_key(&id.into())
    }

    /// Returns the number of registered resources.
    pub fn len(&self) -> usize {
        self.resources.len()
    }

    /// Returns true when no resources are registered.
    pub fn is_empty(&self) -> bool {
        self.resources.is_empty()
    }
}

impl<T> Default for ResourceManager<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{ResourceError, ResourceId, ResourceManager};

    #[test]
    fn registers_and_looks_up_resources_by_id() {
        let mut resources = ResourceManager::new();

        resources.register("sample.title", "Orbis".to_string());

        assert_eq!(
            resources.get("sample.title").map(String::as_str),
            Some("Orbis")
        );
        assert!(resources.contains("sample.title"));
        assert_eq!(resources.len(), 1);
    }

    #[test]
    fn register_replaces_cached_resource() {
        let mut resources = ResourceManager::new();

        assert_eq!(resources.register("sample.title", 1), None);
        assert_eq!(resources.register("sample.title", 2), Some(1));

        assert_eq!(resources.get("sample.title"), Some(&2));
    }

    #[test]
    fn require_reports_missing_resource_id() {
        let resources = ResourceManager::<String>::new();

        assert_eq!(
            resources
                .require("missing")
                .expect_err("resource should be missing"),
            ResourceError::Missing {
                id: ResourceId::new("missing"),
            }
        );
    }

    #[test]
    fn get_mut_allows_cached_resource_updates() {
        let mut resources = ResourceManager::new();
        resources.register("counter", 1);

        *resources.get_mut("counter").expect("counter exists") += 1;

        assert_eq!(resources.get("counter"), Some(&2));
    }
}
