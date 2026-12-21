//! Shared style definitions.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::ids::StyleId;
use crate::property::PropertyValue;

/// A reusable style definition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Style {
    /// Stable style identifier.
    pub id: StyleId,

    /// Human-readable style name.
    pub name: String,

    /// Style properties.
    pub properties: BTreeMap<String, PropertyValue>,
}
