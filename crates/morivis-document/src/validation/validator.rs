//! Main document integrity validator.

use std::collections::{BTreeMap, BTreeSet};

use crate::document::Document;
use crate::ids::{ComponentId, PageId};
use crate::property::{PropertyMap, PropertyValue};
use crate::settings::LayoutSettings;

use super::error::{ComponentScope, ValidationCode, ValidationLocation, ValidationReport};

/// Maximum allowed nesting depth.
pub const DEFAULT_MAX_COMPONENT_DEPTH: usize = 128;

/// Maximum allowed nesting depth for property values and custom JSON data.
pub const DEFAULT_MAX_PROPERTY_DEPTH: usize = 128;

/// Validates the structural integrity of a UI document.
pub fn validate_document(document: &Document) -> ValidationReport {
    let mut report = ValidationReport::default();

    validate_format_version(document, &mut report);
    validate_page_ids(document, &mut report);
    validate_component_ids(document, &mut report);
    validate_shared_definition_references(document, &mut report);
    validate_shared_definition_cycles(document, &mut report);
    validate_component_tree_depth(document, &mut report);
    validate_shared_definition_depth(document, &mut report);
    validate_registry_ids(document, &mut report);
    validate_settings_and_properties(document, &mut report);

    report
}

/// Validates document settings and every property map.
fn validate_settings_and_properties(document: &Document, report: &mut ValidationReport) {
    validate_layout(
        &document.global_settings.layout,
        ValidationLocation::Document,
        report,
    );

    validate_theme(
        document.global_settings.theme.as_deref(),
        ValidationLocation::Document,
        report,
    );

    validate_property_map(
        &document.global_settings.default_values,
        ValidationLocation::Document,
        report,
    );

    for page in &document.pages {
        if let Some(layout) = &page.settings.layout {
            validate_layout(
                layout,
                ValidationLocation::Page { page_id: page.id },
                report,
            );
        }

        validate_theme(
            page.settings.theme.as_deref(),
            ValidationLocation::Page { page_id: page.id },
            report,
        );

        validate_property_map(
            &page.settings.default_values,
            ValidationLocation::Page { page_id: page.id },
            report,
        );

        if let Some(root) = &page.root {
            validate_component_properties(root, ComponentScope::Page(page.id), report);
        }
    }

    for (definition_id, definition) in &document.shared_components {
        validate_component_properties(
            &definition.root,
            ComponentScope::SharedDefinition(*definition_id),
            report,
        );
    }

    for (style_id, style) in &document.styles {
        validate_property_map(
            &style.properties,
            ValidationLocation::Style {
                style_id: *style_id,
            },
            report,
        );
    }
}

fn validate_layout(
    layout: &LayoutSettings,
    location: ValidationLocation,
    report: &mut ValidationReport,
) {
    for (name, value) in [("width", layout.width), ("height", layout.height)] {
        if let Some(value) = value
            && (!value.is_finite() || value < 0.0)
        {
            report.add_issue(
                ValidationCode::InvalidLayoutDimension,
                location.clone(),
                format!("Layout {name} must be finite and non-negative; received {value:?}."),
            );
        }
    }
}

fn validate_theme(
    theme: Option<&str>,
    location: ValidationLocation,
    report: &mut ValidationReport,
) {
    if theme.is_some_and(|value| value.trim().is_empty()) {
        report.add_issue(
            ValidationCode::InvalidThemeIdentifier,
            location,
            "Theme identifier must not be empty or whitespace.",
        );
    }
}

/// Nodes traversed while validating property values.
enum PropertyNode<'a> {
    Value(&'a PropertyValue),
    Json(&'a serde_json::Value),
}

/// Validates nested property values iteratively to avoid recursive traversal.
fn validate_property_map(
    properties: &PropertyMap,
    location: ValidationLocation,
    report: &mut ValidationReport,
) {
    let mut stack: Vec<(PropertyNode<'_>, usize, String)> = Vec::new();

    for (name, value) in properties {
        if name.trim().is_empty() {
            report.add_issue(
                ValidationCode::EmptyPropertyName,
                location.clone(),
                "Property name must not be empty or whitespace.",
            );
        }

        stack.push((PropertyNode::Value(value), 1, name.clone()));
    }

    while let Some((node, depth, property_path)) = stack.pop() {
        if depth > DEFAULT_MAX_PROPERTY_DEPTH {
            report.add_issue(
                ValidationCode::PropertyDepthExceeded,
                location.clone(),
                format!(
                    "Property '{property_path}' exceeds the maximum nesting depth of {}.",
                    DEFAULT_MAX_PROPERTY_DEPTH
                ),
            );
            continue;
        }

        match node {
            PropertyNode::Value(value) => match value {
                PropertyValue::Float(number) if !number.is_finite() => {
                    report.add_issue(
                        ValidationCode::NonFiniteFloat,
                        location.clone(),
                        format!(
                            "Property '{property_path}' contains a non-finite floating-point value."
                        ),
                    );
                }
                PropertyValue::Custom { type_id, data } => {
                    if type_id.trim().is_empty() {
                        report.add_issue(
                            ValidationCode::EmptyCustomTypeId,
                            location.clone(),
                            format!(
                                "Custom property '{property_path}' has an empty type identifier."
                            ),
                        );
                    }

                    stack.push((
                        PropertyNode::Json(data),
                        depth + 1,
                        format!("{property_path}.<custom-data>"),
                    ));
                }
                PropertyValue::Array(values) => {
                    for (index, child) in values.iter().enumerate() {
                        stack.push((
                            PropertyNode::Value(child),
                            depth + 1,
                            format!("{property_path}[{index}]"),
                        ));
                    }
                }
                PropertyValue::Object(object) => {
                    for (name, child) in object {
                        if name.trim().is_empty() {
                            report.add_issue(
                                ValidationCode::EmptyPropertyName,
                                location.clone(),
                                format!("Nested property in '{property_path}' has an empty name."),
                            );
                        }

                        stack.push((
                            PropertyNode::Value(child),
                            depth + 1,
                            format!("{property_path}.{name}"),
                        ));
                    }
                }
                _ => {}
            },
            PropertyNode::Json(value) => match value {
                serde_json::Value::Array(values) => {
                    for (index, child) in values.iter().enumerate() {
                        stack.push((
                            PropertyNode::Json(child),
                            depth + 1,
                            format!("{property_path}[{index}]"),
                        ));
                    }
                }
                serde_json::Value::Object(object) => {
                    for (name, child) in object {
                        stack.push((
                            PropertyNode::Json(child),
                            depth + 1,
                            format!("{property_path}.{name}"),
                        ));
                    }
                }
                _ => {}
            },
        }
    }
}

fn validate_component_properties(
    root: &crate::component::ComponentNode,
    scope: ComponentScope,
    report: &mut ValidationReport,
) {
    let mut stack = vec![(root, vec![root.id])];

    while let Some((component, path)) = stack.pop() {
        validate_property_map(
            &component.properties,
            ValidationLocation::Component {
                scope: scope.clone(),
                component_path: path.clone(),
            },
            report,
        );

        for child in component.children.iter().rev() {
            let mut child_path = path.clone();
            child_path.push(child.id);
            stack.push((child, child_path));
        }
    }
}

fn validate_format_version(document: &Document, report: &mut ValidationReport) {
    if document.format_version == 0 {
        report.add_issue(
            ValidationCode::InvalidFormatVersion,
            ValidationLocation::Document,
            "Document format version must be greater than zero.",
        );
    }
}

fn validate_page_ids(document: &Document, report: &mut ValidationReport) {
    let mut seen = BTreeSet::<PageId>::new();

    for page in &document.pages {
        if !seen.insert(page.id) {
            report.add_issue(
                ValidationCode::DuplicatePageId,
                ValidationLocation::Page { page_id: page.id },
                format!("Duplicate page identifier: {:?}", page.id),
            );
        }
    }
}

/// Checks component identifier uniqueness across the entire document.
fn validate_component_ids(document: &Document, report: &mut ValidationReport) {
    let mut seen = BTreeSet::<ComponentId>::new();

    for page in &document.pages {
        if let Some(root) = &page.root {
            let mut path = Vec::new();

            validate_component_tree(
                root,
                ComponentScope::Page(page.id),
                &mut path,
                &mut seen,
                report,
            );
        }
    }

    for (definition_id, definition) in &document.shared_components {
        let mut path = Vec::new();

        validate_component_tree(
            &definition.root,
            ComponentScope::SharedDefinition(*definition_id),
            &mut path,
            &mut seen,
            report,
        );
    }
}

/// Recursively validates component IDs in a component tree.
fn validate_component_tree(
    root: &crate::component::ComponentNode,
    scope: ComponentScope,
    _path: &mut Vec<ComponentId>,
    seen: &mut BTreeSet<ComponentId>,
    report: &mut ValidationReport,
) {
    let mut stack = vec![(root, vec![root.id])];

    while let Some((component, path)) = stack.pop() {
        if !seen.insert(component.id) {
            report.add_issue(
                ValidationCode::DuplicateComponentId,
                ValidationLocation::Component {
                    scope: scope.clone(),
                    component_path: path.clone(),
                },
                format!("Duplicate component identifier: {:?}", component.id),
            );
        }

        for child in component.children.iter().rev() {
            let mut child_path = path.clone();
            child_path.push(child.id);
            stack.push((child, child_path));
        }
    }
}

/// Checks that every Shared Component reference points to an existing definition.
fn validate_shared_definition_references(document: &Document, report: &mut ValidationReport) {
    for page in &document.pages {
        if let Some(root) = &page.root {
            let mut path = Vec::new();

            validate_definition_references_in_tree(
                document,
                root,
                ComponentScope::Page(page.id),
                &mut path,
                report,
            );
        }
    }

    for (definition_id, definition) in &document.shared_components {
        let mut path = Vec::new();

        validate_definition_references_in_tree(
            document,
            &definition.root,
            ComponentScope::SharedDefinition(*definition_id),
            &mut path,
            report,
        );
    }
}

/// Recursively checks Shared Component references in a component tree.
fn validate_definition_references_in_tree(
    document: &Document,
    root: &crate::component::ComponentNode,
    scope: ComponentScope,
    _path: &mut Vec<crate::ids::ComponentId>,
    report: &mut ValidationReport,
) {
    let mut stack = vec![(root, vec![root.id])];

    while let Some((component, path)) = stack.pop() {
        if let crate::component::ComponentKind::Shared { definition_id } = &component.kind
            && !document.shared_components.contains_key(definition_id)
        {
            report.add_issue(
                ValidationCode::MissingSharedDefinition,
                ValidationLocation::Component {
                    scope: scope.clone(),
                    component_path: path.clone(),
                },
                format!(
                    "Component references missing shared definition: {:?}",
                    definition_id
                ),
            );
        }

        for child in component.children.iter().rev() {
            let mut child_path = path.clone();
            child_path.push(child.id);
            stack.push((child, child_path));
        }
    }
}

/// Detects cycles in the Shared Component Definition dependency graph.
fn validate_shared_definition_cycles(document: &Document, report: &mut ValidationReport) {
    let mut graph =
        BTreeMap::<crate::ids::ComponentDefinitionId, Vec<crate::ids::ComponentDefinitionId>>::new(
        );

    // Build the dependency graph without recursive component traversal.
    for (definition_id, definition) in &document.shared_components {
        let mut dependencies = BTreeSet::new();
        let mut nodes = vec![&definition.root];

        while let Some(node) = nodes.pop() {
            if let crate::component::ComponentKind::Shared {
                definition_id: dependency_id,
            } = &node.kind
                && document.shared_components.contains_key(dependency_id)
            {
                dependencies.insert(*dependency_id);
            }

            nodes.extend(node.children.iter());
        }

        graph.insert(*definition_id, dependencies.into_iter().collect());
    }

    // 0 = unseen, 1 = active, 2 = completed.
    let mut states = BTreeMap::<crate::ids::ComponentDefinitionId, u8>::new();

    for start in graph.keys().copied() {
        if states.get(&start).copied().unwrap_or(0) != 0 {
            continue;
        }

        let mut stack = vec![(start, 0usize)];
        let mut active_path = vec![start];
        states.insert(start, 1);

        while let Some((current, next_index)) = stack.last_mut() {
            let dependencies = graph.get(current).map(Vec::as_slice).unwrap_or(&[]);

            if *next_index >= dependencies.len() {
                let completed = *current;
                stack.pop();
                active_path.pop();
                states.insert(completed, 2);
                continue;
            }

            let dependency = dependencies[*next_index];
            *next_index += 1;

            match states.get(&dependency).copied().unwrap_or(0) {
                0 => {
                    states.insert(dependency, 1);
                    stack.push((dependency, 0));
                    active_path.push(dependency);
                }
                1 => {
                    let cycle_start = active_path
                        .iter()
                        .position(|id| *id == dependency)
                        .unwrap_or(0);

                    let mut cycle = active_path[cycle_start..]
                        .iter()
                        .map(|id| format!("{:?}", id))
                        .collect::<Vec<_>>();

                    cycle.push(format!("{:?}", dependency));

                    report.add_issue(
                        ValidationCode::SharedDefinitionCycle,
                        ValidationLocation::SharedDefinition {
                            definition_id: *current,
                        },
                        format!(
                            "Shared component definition cycle detected: {}",
                            cycle.join(" -> ")
                        ),
                    );
                }
                2 => {}
                _ => unreachable!(),
            }
        }
    }
}

/// Checks component tree nesting depth on pages and shared definitions.
fn validate_component_tree_depth(document: &Document, report: &mut ValidationReport) {
    for page in &document.pages {
        if let Some(root) = &page.root {
            validate_tree_depth(root, ComponentScope::Page(page.id), report);
        }
    }

    for (definition_id, definition) in &document.shared_components {
        validate_tree_depth(
            &definition.root,
            ComponentScope::SharedDefinition(*definition_id),
            report,
        );
    }
}

/// Iteratively checks the depth of one component tree.
/// The root component has depth 1.
fn validate_tree_depth(
    root: &crate::component::ComponentNode,
    scope: ComponentScope,
    report: &mut ValidationReport,
) {
    let mut stack = vec![(root, 1usize, vec![root.id])];

    while let Some((component, depth, path)) = stack.pop() {
        if depth > DEFAULT_MAX_COMPONENT_DEPTH {
            report.add_issue(
                ValidationCode::ComponentTreeDepthExceeded,
                ValidationLocation::Component {
                    scope: scope.clone(),
                    component_path: path,
                },
                format!(
                    "Component tree depth exceeds the maximum of {} levels.",
                    DEFAULT_MAX_COMPONENT_DEPTH
                ),
            );

            // Do not descend further into an already invalid branch.
            continue;
        }

        for child in component.children.iter().rev() {
            let mut child_path = path.clone();
            child_path.push(child.id);

            stack.push((child, depth + 1, child_path));
        }
    }
}

/// Checks the maximum expansion depth of Shared Component Definitions.
///
/// The dependency graph is processed in reverse topological order.
/// Each definition's longest expansion depth is calculated once, avoiding
/// exponential enumeration of paths in branching DAGs.
///
/// Cyclic nodes and nodes depending on cycles are omitted here because
/// cycles are reported separately by `validate_shared_definition_cycles`.
fn validate_shared_definition_depth(document: &Document, report: &mut ValidationReport) {
    use crate::ids::ComponentDefinitionId;
    use std::collections::{BTreeMap, BTreeSet, VecDeque};

    // Build direct definition dependencies.
    let mut graph = BTreeMap::<ComponentDefinitionId, Vec<ComponentDefinitionId>>::new();

    for (definition_id, definition) in &document.shared_components {
        let mut dependencies = BTreeSet::new();
        let mut nodes = vec![&definition.root];

        while let Some(node) = nodes.pop() {
            if let crate::component::ComponentKind::Shared {
                definition_id: dependency_id,
            } = &node.kind
                && document.shared_components.contains_key(dependency_id)
            {
                dependencies.insert(*dependency_id);
            }

            nodes.extend(node.children.iter());
        }

        graph.insert(*definition_id, dependencies.into_iter().collect());
    }

    // For every node, count its unresolved dependencies.
    // Also build the reverse edges: dependency -> definitions using it.
    let mut remaining = BTreeMap::<ComponentDefinitionId, usize>::new();
    let mut dependents = BTreeMap::<ComponentDefinitionId, Vec<ComponentDefinitionId>>::new();

    for (definition_id, dependencies) in &graph {
        remaining.insert(*definition_id, dependencies.len());

        for dependency in dependencies {
            dependents
                .entry(*dependency)
                .or_default()
                .push(*definition_id);
        }
    }

    // Definitions without dependencies have expansion depth 1.
    let mut queue = VecDeque::new();

    for (definition_id, count) in &remaining {
        if *count == 0 {
            queue.push_back(*definition_id);
        }
    }

    let mut longest_depth = BTreeMap::<ComponentDefinitionId, usize>::new();

    while let Some(dependency) = queue.pop_front() {
        let dependency_depth = longest_depth.get(&dependency).copied().unwrap_or(1);

        if let Some(parents) = dependents.get(&dependency) {
            for parent in parents {
                let candidate_depth = dependency_depth + 1;

                longest_depth
                    .entry(*parent)
                    .and_modify(|depth| *depth = (*depth).max(candidate_depth))
                    .or_insert(candidate_depth);

                let unresolved = remaining
                    .get_mut(parent)
                    .expect("every dependency parent must exist in the graph");

                *unresolved -= 1;

                if *unresolved == 0 {
                    queue.push_back(*parent);
                }
            }
        }

        longest_depth.entry(dependency).or_insert(1);
    }

    // Nodes not processed by Kahn's algorithm belong to, or depend on,
    // cyclic regions. The cycle validator reports those separately.
    for (definition_id, depth) in longest_depth {
        if depth > DEFAULT_MAX_COMPONENT_DEPTH {
            report.add_issue(
                ValidationCode::SharedDefinitionDepthExceeded,
                ValidationLocation::SharedDefinition {
                    definition_id,
                },
                format!(
                    "Shared definition expansion depth exceeds the maximum of {} levels (starting at {:?}).",
                    DEFAULT_MAX_COMPONENT_DEPTH,
                    definition_id
                ),
            );
        }
    }
}

fn validate_registry_ids(document: &Document, report: &mut ValidationReport) {
    for (key, definition) in &document.shared_components {
        if *key != definition.id {
            report.add_issue(
                ValidationCode::RegistryIdMismatch,
                ValidationLocation::SharedDefinition {
                    definition_id: *key,
                },
                format!(
                    "Shared component registry key {:?} does not match its stored identifier {:?}.",
                    key, definition.id
                ),
            );
        }
    }

    for (key, resource) in &document.resources {
        if *key != resource.id {
            report.add_issue(
                ValidationCode::RegistryIdMismatch,
                ValidationLocation::Resource { resource_id: *key },
                format!(
                    "Resource registry key {:?} does not match its stored identifier {:?}.",
                    key, resource.id
                ),
            );
        }
    }

    for (key, style) in &document.styles {
        if *key != style.id {
            report.add_issue(
                ValidationCode::RegistryIdMismatch,
                ValidationLocation::Style { style_id: *key },
                format!(
                    "Style registry key {:?} does not match its stored identifier {:?}.",
                    key, style.id
                ),
            );
        }
    }
}
