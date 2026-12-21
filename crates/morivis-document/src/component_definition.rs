//! Reusable shared component definitions.

use serde::{Deserialize, Serialize};

use crate::component::ComponentNode;
use crate::ids::ComponentDefinitionId;

/// A reusable component definition stored in a document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentDefinition {
    /// Stable definition identifier.
    pub id: ComponentDefinitionId,

    /// Human-readable definition name.
    pub name: String,

    /// Root of the shared component tree.
    pub root: ComponentNode,
}

impl ComponentDefinition {
    /// Creates a new shared component definition.
    pub fn new(name: impl Into<String>, root: ComponentNode) -> Self {
        Self {
            id: ComponentDefinitionId::new(),
            name: name.into(),
            root,
        }
    }
}
