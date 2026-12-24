use morivis_document::{
    ComponentDefinition, ComponentDefinitionId, ComponentKind, ComponentNode, Document, Page,
    ValidationCode, validate_document,
};

fn has_code(document: &Document, code: ValidationCode) -> bool {
    validate_document(document)
        .issues
        .iter()
        .any(|issue| issue.code == code)
}

#[test]
fn valid_document_passes_integrity_validation() {
    let mut document = Document::new("Valid Document");
    document.pages.push(Page::new("Home"));

    let report = validate_document(&document);

    assert!(report.is_valid(), "{:#?}", report.issues);
}

#[test]
fn validator_detects_invalid_format_version() {
    let mut document = Document::new("Invalid Version");
    document.format_version = 0;

    assert!(has_code(&document, ValidationCode::InvalidFormatVersion));
}

#[test]
fn validator_detects_duplicate_page_ids() {
    let mut document = Document::new("Duplicate Pages");
    let first = Page::new("First");
    let mut second = Page::new("Second");
    second.id = first.id;

    document.pages.push(first);
    document.pages.push(second);

    assert!(has_code(&document, ValidationCode::DuplicatePageId));
}

#[test]
fn validator_detects_duplicate_component_ids() {
    let mut document = Document::new("Duplicate Components");

    let mut root = ComponentNode::new("container");
    let mut child = ComponentNode::new("button");
    child.id = root.id;
    root.children.push(child);

    let mut page = Page::new("Home");
    page.root = Some(root);
    document.pages.push(page);

    assert!(has_code(&document, ValidationCode::DuplicateComponentId));
}

#[test]
fn validator_detects_missing_shared_definition() {
    let mut document = Document::new("Missing Definition");
    let mut page = Page::new("Home");
    page.root = Some(ComponentNode::from_definition(ComponentDefinitionId::new()));
    document.pages.push(page);

    assert!(has_code(&document, ValidationCode::MissingSharedDefinition));
}

#[test]
fn validator_detects_shared_definition_cycle() {
    let mut document = Document::new("Definition Cycle");

    let first_id = ComponentDefinitionId::new();
    let second_id = ComponentDefinitionId::new();

    let first = ComponentDefinition {
        id: first_id,
        name: "First".to_string(),
        root: ComponentNode::from_definition(second_id),
    };

    let second = ComponentDefinition {
        id: second_id,
        name: "Second".to_string(),
        root: ComponentNode::from_definition(first_id),
    };

    document.shared_components.insert(first_id, first);
    document.shared_components.insert(second_id, second);

    assert!(has_code(&document, ValidationCode::SharedDefinitionCycle));
}

#[test]
fn validator_detects_component_tree_depth_exceeded() {
    let mut document = Document::new("Deep Component Tree");

    let mut root = ComponentNode::new("node");
    let mut current = &mut root;

    for _ in 1..129 {
        current.children.push(ComponentNode::new("node"));
        current = current.children.last_mut().unwrap();
    }

    let mut page = Page::new("Deep Page");
    page.root = Some(root);
    document.pages.push(page);

    assert!(has_code(
        &document,
        ValidationCode::ComponentTreeDepthExceeded
    ));
}

#[test]
fn validator_detects_shared_definition_expansion_depth_exceeded() {
    let mut document = Document::new("Deep Definition Chain");
    let ids: Vec<_> = (0..129).map(|_| ComponentDefinitionId::new()).collect();

    for index in 0..ids.len() {
        let root = if let Some(next_id) = ids.get(index + 1) {
            ComponentNode::from_definition(*next_id)
        } else {
            ComponentNode::new("leaf")
        };

        let definition = ComponentDefinition {
            id: ids[index],
            name: format!("Definition {index}"),
            root,
        };

        document.shared_components.insert(ids[index], definition);
    }

    assert!(has_code(
        &document,
        ValidationCode::SharedDefinitionDepthExceeded
    ));
}

#[test]
fn cyclic_definitions_do_not_cause_unbounded_depth_traversal() {
    let mut document = Document::new("Cyclic Definitions");

    let first_id = ComponentDefinitionId::new();
    let second_id = ComponentDefinitionId::new();

    document.shared_components.insert(
        first_id,
        ComponentDefinition {
            id: first_id,
            name: "First".to_string(),
            root: ComponentNode::from_definition(second_id),
        },
    );

    document.shared_components.insert(
        second_id,
        ComponentDefinition {
            id: second_id,
            name: "Second".to_string(),
            root: ComponentNode::from_definition(first_id),
        },
    );

    let report = validate_document(&document);

    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == ValidationCode::SharedDefinitionCycle)
    );

    assert!(
        !report
            .issues
            .iter()
            .any(|issue| { issue.code == ValidationCode::SharedDefinitionDepthExceeded })
    );
}

#[test]
fn validator_detects_shared_definition_registry_id_mismatch() {
    let mut document = Document::new("Registry Mismatch");

    let definition = ComponentDefinition::new("Definition", ComponentNode::new("button"));
    let registry_id = definition.id;
    let mut stored_definition = definition;
    stored_definition.id = ComponentDefinitionId::new();

    document
        .shared_components
        .insert(registry_id, stored_definition);

    assert!(has_code(&document, ValidationCode::RegistryIdMismatch));
}

#[test]
fn shared_component_kind_remains_explicitly_identifiable() {
    let definition_id = ComponentDefinitionId::new();
    let component = ComponentNode::from_definition(definition_id);

    assert!(matches!(
        component.kind,
        ComponentKind::Shared { definition_id: id } if id == definition_id
    ));
}

#[test]
fn validator_rejects_negative_layout_dimensions() {
    let mut document = Document::new("Negative Layout");
    document.global_settings.layout.width = Some(-1.0);

    assert!(has_code(&document, ValidationCode::InvalidLayoutDimension));
}

#[test]
fn validator_rejects_non_finite_layout_dimensions() {
    let mut document = Document::new("Non-finite Layout");
    document.global_settings.layout.height = Some(f32::INFINITY);

    assert!(has_code(&document, ValidationCode::InvalidLayoutDimension));
}

#[test]
fn validator_allows_zero_layout_dimensions() {
    let mut document = Document::new("Zero Layout");
    document.global_settings.layout.width = Some(0.0);
    document.global_settings.layout.height = Some(0.0);

    assert!(!has_code(&document, ValidationCode::InvalidLayoutDimension));
}

#[test]
fn validator_rejects_empty_theme_identifier() {
    let mut document = Document::new("Empty Theme");
    document.global_settings.theme = Some("   ".to_string());

    assert!(has_code(&document, ValidationCode::InvalidThemeIdentifier));
}

#[test]
fn validator_detects_invalid_nested_property_values() {
    use morivis_document::PropertyValue;

    let mut document = Document::new("Invalid Properties");
    let mut root = ComponentNode::new("container");

    root.properties.insert(
        "settings".to_string(),
        PropertyValue::Object(
            [("opacity".to_string(), PropertyValue::Float(f64::NAN))]
                .into_iter()
                .collect(),
        ),
    );

    let mut page = Page::new("Home");
    page.root = Some(root);
    document.pages.push(page);

    assert!(has_code(&document, ValidationCode::NonFiniteFloat));
}

#[test]
fn validator_detects_empty_property_names_and_custom_type_ids() {
    use morivis_document::PropertyValue;

    let mut document = Document::new("Invalid Property Metadata");

    document.global_settings.default_values.insert(
        " ".to_string(),
        PropertyValue::custom("", serde_json::json!({"value": 1})),
    );

    let report = validate_document(&document);

    assert!(
        report
            .issues
            .iter()
            .any(|issue| { issue.code == ValidationCode::EmptyPropertyName })
    );

    assert!(
        report
            .issues
            .iter()
            .any(|issue| { issue.code == ValidationCode::EmptyCustomTypeId })
    );
}

#[test]
fn validator_allows_property_depth_at_limit() {
    use morivis_document::{DEFAULT_MAX_PROPERTY_DEPTH, PropertyValue};

    let mut value = PropertyValue::String("leaf".to_string());

    for _ in 1..DEFAULT_MAX_PROPERTY_DEPTH {
        value = PropertyValue::Array(vec![value]);
    }

    let mut document = Document::new("Property Depth At Limit");
    document
        .global_settings
        .default_values
        .insert("nested".to_string(), value);

    assert!(!has_code(&document, ValidationCode::PropertyDepthExceeded));
}

#[test]
fn validator_detects_property_depth_exceeded() {
    use morivis_document::{DEFAULT_MAX_PROPERTY_DEPTH, PropertyValue};

    let mut value = PropertyValue::String("leaf".to_string());

    for _ in 0..DEFAULT_MAX_PROPERTY_DEPTH {
        value = PropertyValue::Array(vec![value]);
    }

    let mut document = Document::new("Property Depth Exceeded");
    document
        .global_settings
        .default_values
        .insert("nested".to_string(), value);

    assert!(has_code(&document, ValidationCode::PropertyDepthExceeded));
}

#[test]
fn validator_counts_custom_json_depth_towards_property_limit() {
    use morivis_document::{DEFAULT_MAX_PROPERTY_DEPTH, PropertyValue};

    let mut data = serde_json::Value::Null;

    // Custom occupies level 1; its JSON payload begins at level 2.
    for _ in 0..DEFAULT_MAX_PROPERTY_DEPTH - 1 {
        data = serde_json::json!({"nested": data});
    }

    let mut document = Document::new("Custom JSON Depth Exceeded");
    document.global_settings.default_values.insert(
        "custom".to_string(),
        PropertyValue::custom("example.type", data),
    );

    assert!(has_code(&document, ValidationCode::PropertyDepthExceeded));
}

#[test]
fn validator_allows_custom_json_depth_at_limit() {
    use morivis_document::{DEFAULT_MAX_PROPERTY_DEPTH, PropertyValue};

    let mut data = serde_json::Value::Null;

    for _ in 0..DEFAULT_MAX_PROPERTY_DEPTH - 2 {
        data = serde_json::json!({"nested": data});
    }

    let mut document = Document::new("Custom JSON Depth At Limit");
    document.global_settings.default_values.insert(
        "custom".to_string(),
        PropertyValue::custom("example.type", data),
    );

    assert!(!has_code(&document, ValidationCode::PropertyDepthExceeded));
}

#[test]
fn validator_handles_large_branching_shared_definition_graph() {
    let mut document = Document::new("Branching Shared Definition Graph");

    // Every definition in a layer references both definitions in the next
    // layer. This creates exponentially many possible paths but only a
    // linear number of graph nodes and edges.
    const LAYERS: usize = 32;

    let ids: Vec<Vec<_>> = (0..LAYERS)
        .map(|_| vec![ComponentDefinitionId::new(), ComponentDefinitionId::new()])
        .collect();

    for layer in 0..LAYERS {
        for branch in 0..2 {
            let root = if layer + 1 < LAYERS {
                let mut root = ComponentNode::from_definition(ids[layer + 1][0]);
                root.add_child(ComponentNode::from_definition(ids[layer + 1][1]));
                root
            } else {
                ComponentNode::new("leaf")
            };

            document.shared_components.insert(
                ids[layer][branch],
                ComponentDefinition {
                    id: ids[layer][branch],
                    name: format!("Layer {layer}, branch {branch}"),
                    root,
                },
            );
        }
    }

    let report = validate_document(&document);

    assert!(
        !report
            .issues
            .iter()
            .any(|issue| { issue.code == ValidationCode::SharedDefinitionDepthExceeded }),
        "{:#?}",
        report.issues
    );
    assert!(report.is_valid(), "{:#?}", report.issues);
}
