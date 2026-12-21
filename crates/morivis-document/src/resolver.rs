//! Resolves effective component properties.

use crate::component::{ComponentKind, ComponentNode};
use crate::document::Document;
use crate::ids::ComponentDefinitionId;
use crate::property::PropertyMap;

/// Errors that can occur while resolving component properties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvePropertiesError {
    /// The referenced shared component definition does not exist.
    MissingDefinition(ComponentDefinitionId),
}

/// Resolves the effective properties of a component.
///
/// Built-in components use their own properties.
///
/// Shared components inherit properties from the root component
/// of their definition. Instance properties override inherited values.
///
/// Nested objects are replaced as a whole, not recursively merged.
pub fn resolve_component_properties(
    document: &Document,
    component: &ComponentNode,
) -> Result<PropertyMap, ResolvePropertiesError> {
    let mut properties = match &component.kind {
        ComponentKind::BuiltIn { .. } => component.properties.clone(),

        ComponentKind::Shared { definition_id } => {
            let definition = document
                .get_component_definition(*definition_id)
                .ok_or(ResolvePropertiesError::MissingDefinition(*definition_id))?;

            definition.root.properties.clone()
        }
    };

    for (key, value) in &component.properties {
        properties.insert(key.clone(), value.clone());
    }

    Ok(properties)
}
