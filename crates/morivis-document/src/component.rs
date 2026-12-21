//! Component types and recursive component instances.

use serde::{Deserialize, Serialize};

use crate::ids::{ComponentDefinitionId, ComponentId};
use crate::property::PropertyMap;

/// Defines the origin of a component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ComponentKind {
    /// A built-in component provided by the engine.
    BuiltIn {
        /// Stable component type identifier.
        type_id: String,
    },

    /// An instance of a shared component definition.
    Shared {
        /// Identifier of the referenced definition.
        definition_id: ComponentDefinitionId,
    },
}

/// A node in the recursive UI component tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentNode {
    /// Unique identifier of this component instance.
    pub id: ComponentId,

    /// Component origin and type.
    pub kind: ComponentKind,

    /// Component properties or shared component overrides.
    pub properties: PropertyMap,

    /// Child components, preserving their order.
    pub children: Vec<ComponentNode>,
}

impl ComponentNode {
    /// Creates a new built-in component node.
    pub fn new(type_id: impl Into<String>) -> Self {
        Self {
            id: ComponentId::new(),
            kind: ComponentKind::BuiltIn {
                type_id: type_id.into(),
            },
            properties: PropertyMap::default(),
            children: Vec::new(),
        }
    }

    /// Creates an instance of a shared component definition.
    pub fn from_definition(definition_id: ComponentDefinitionId) -> Self {
        Self {
            id: ComponentId::new(),
            kind: ComponentKind::Shared { definition_id },
            properties: PropertyMap::default(),
            children: Vec::new(),
        }
    }

    /// Adds a child component and returns its identifier.
    pub fn add_child(&mut self, child: ComponentNode) -> ComponentId {
        let id = child.id;
        self.children.push(child);
        id
    }
}
