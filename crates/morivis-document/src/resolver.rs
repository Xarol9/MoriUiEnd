//! Resolves effective component properties.

use std::collections::BTreeSet;

use crate::component::{ComponentKind, ComponentNode};
use crate::document::Document;
use crate::ids::ComponentDefinitionId;
use crate::property::PropertyMap;

/// Errors that can occur while resolving component properties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvePropertiesError {
    /// The referenced shared component definition does not exist.
    MissingDefinition(ComponentDefinitionId),

    /// Shared component definitions contain a dependency cycle.
    CircularDefinition(ComponentDefinitionId),

    /// Shared component expansion exceeds the maximum supported depth.
    DefinitionDepthExceeded {
        definition_id: ComponentDefinitionId,
        max_depth: usize,
    },
}

/// Resolves the effective properties of a component.
///
/// Built-in components use their own properties.
///
/// Shared components recursively inherit properties from the root component
/// of their definition. Instance properties override inherited values.
///
/// Nested objects are replaced as a whole, not recursively merged.
///
/// The resolver independently protects against missing definitions, cycles,
/// and excessive expansion depth, even when the document was not validated.
pub fn resolve_component_properties(
    document: &Document,
    component: &ComponentNode,
) -> Result<PropertyMap, ResolvePropertiesError> {
    let mut active = BTreeSet::new();

    resolve_component_properties_inner(document, component, 1, &mut active)
}

fn resolve_component_properties_inner(
    document: &Document,
    component: &ComponentNode,
    depth: usize,
    active: &mut BTreeSet<ComponentDefinitionId>,
) -> Result<PropertyMap, ResolvePropertiesError> {
    let mut properties = match &component.kind {
        ComponentKind::BuiltIn { .. } => component.properties.clone(),

        ComponentKind::Shared { definition_id } => {
            let max_depth = crate::validation::DEFAULT_MAX_COMPONENT_DEPTH;

            if depth > max_depth {
                return Err(ResolvePropertiesError::DefinitionDepthExceeded {
                    definition_id: *definition_id,
                    max_depth,
                });
            }

            if !active.insert(*definition_id) {
                return Err(ResolvePropertiesError::CircularDefinition(*definition_id));
            }

            let result = match document.get_component_definition(*definition_id) {
                Some(definition) => resolve_component_properties_inner(
                    document,
                    &definition.root,
                    depth + 1,
                    active,
                ),
                None => Err(ResolvePropertiesError::MissingDefinition(*definition_id)),
            };

            active.remove(definition_id);

            result?
        }
    };

    // Instance-level values always take priority over inherited values.
    for (key, value) in &component.properties {
        properties.insert(key.clone(), value.clone());
    }

    Ok(properties)
}
