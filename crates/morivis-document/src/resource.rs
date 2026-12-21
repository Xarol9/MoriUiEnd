//! Shared resources used by UI documents.

use serde::{Deserialize, Serialize};

use crate::ids::ResourceId;

/// A resource referenced by the UI document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resource {
    /// Stable resource identifier.
    pub id: ResourceId,

    /// Human-readable resource name.
    pub name: String,

    /// Resource type.
    pub resource_type: ResourceType,

    /// Path relative to the project root.
    pub path: String,
}

/// Supported resource categories.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceType {
    Image,
    Font,
    Icon,
    Audio,
    Video,
    Other(String),
}
