//! Metadata describing a UI document.

use serde::{Deserialize, Serialize};

/// Human-readable information about a UI document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentMetadata {
    /// Document name.
    pub name: String,

    /// Optional document description.
    pub description: Option<String>,

    /// Optional document author.
    pub author: Option<String>,
}

impl DocumentMetadata {
    /// Creates document metadata with the given name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            author: None,
        }
    }
}
