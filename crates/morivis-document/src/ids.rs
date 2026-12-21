//! Stable identifiers for UI document entities.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Generates a new UUID.
fn new_uuid() -> Uuid {
    Uuid::new_v4()
}

/// Unique identifier of a UI document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DocumentId(pub Uuid);

/// Unique identifier of a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PageId(pub Uuid);

/// Unique identifier of a component instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ComponentId(pub Uuid);

/// Unique identifier of a shared component definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ComponentDefinitionId(pub Uuid);

/// Unique identifier of a resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ResourceId(pub Uuid);

/// Unique identifier of a style definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct StyleId(pub Uuid);

macro_rules! impl_id {
    ($($name:ident),+ $(,)?) => {
        $(
            impl $name {
                /// Creates a new identifier.
                pub fn new() -> Self {
                    Self(new_uuid())
                }

                /// Returns the underlying UUID.
                pub fn as_uuid(&self) -> &Uuid {
                    &self.0
                }
            }

            impl Default for $name {
                fn default() -> Self {
                    Self::new()
                }
            }
        )+
    };
}

impl_id!(
    DocumentId,
    PageId,
    ComponentId,
    ComponentDefinitionId,
    ResourceId,
    StyleId,
);
