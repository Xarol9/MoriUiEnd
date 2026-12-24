use morivis_document::{
    ComponentDefinition, ComponentKind, ComponentNode, Document, PropertyValue,
    resolve_component_properties,
};

#[test]
fn resolver_returns_builtin_component_properties() {
    let document = Document::new("Test Document");

    let mut component = ComponentNode::new("button");
    component.properties.insert(
        "text".to_string(),
        PropertyValue::String("Click me".to_string()),
    );

    let result = resolve_component_properties(&document, &component).unwrap();

    assert_eq!(
        result.get("text"),
        Some(&PropertyValue::String("Click me".to_string()))
    );
}

#[test]
fn resolver_inherits_shared_component_properties() {
    let mut document = Document::new("Test Document");

    let mut root = ComponentNode::new("button");
    root.properties.insert(
        "background".to_string(),
        PropertyValue::String("#303030".to_string()),
    );
    root.properties.insert(
        "foreground".to_string(),
        PropertyValue::String("#FFFFFF".to_string()),
    );

    let definition = ComponentDefinition::new("Primary Button", root);
    let definition_id = document.add_component_definition(definition).unwrap();

    let instance = ComponentNode::from_definition(definition_id);

    let result = resolve_component_properties(&document, &instance).unwrap();

    assert_eq!(
        result.get("background"),
        Some(&PropertyValue::String("#303030".to_string()))
    );
    assert_eq!(
        result.get("foreground"),
        Some(&PropertyValue::String("#FFFFFF".to_string()))
    );
}

#[test]
fn resolver_applies_shared_component_overrides() {
    let mut document = Document::new("Test Document");

    let mut root = ComponentNode::new("button");
    root.properties.insert(
        "background".to_string(),
        PropertyValue::String("#303030".to_string()),
    );
    root.properties
        .insert("padding".to_string(), PropertyValue::Integer(12));

    let definition = ComponentDefinition::new("Primary Button", root);
    let definition_id = document.add_component_definition(definition).unwrap();

    let mut instance = ComponentNode::from_definition(definition_id);
    instance.properties.insert(
        "background".to_string(),
        PropertyValue::String("#FF0000".to_string()),
    );

    let result = resolve_component_properties(&document, &instance).unwrap();

    assert_eq!(
        result.get("background"),
        Some(&PropertyValue::String("#FF0000".to_string()))
    );
    assert_eq!(result.get("padding"), Some(&PropertyValue::Integer(12)));
}

#[test]
fn resolver_reports_missing_shared_component_definition() {
    let document = Document::new("Test Document");

    let instance = ComponentNode {
        id: Default::default(),
        kind: ComponentKind::Shared {
            definition_id: Default::default(),
        },
        properties: Default::default(),
        children: Vec::new(),
    };

    let result = resolve_component_properties(&document, &instance);

    assert!(result.is_err());
}

#[test]
fn resolver_recursively_inherits_nested_shared_definitions() {
    let mut document = Document::new("Nested Shared Definitions");

    let mut base_root = ComponentNode::new("button");
    base_root.properties.insert(
        "background".to_string(),
        PropertyValue::String("#303030".to_string()),
    );
    base_root
        .properties
        .insert("padding".to_string(), PropertyValue::Integer(12));

    let base_id = document
        .add_component_definition(ComponentDefinition::new("Base", base_root))
        .unwrap();

    let mut middle_root = ComponentNode::from_definition(base_id);
    middle_root.properties.insert(
        "foreground".to_string(),
        PropertyValue::String("#FFFFFF".to_string()),
    );

    let middle_id = document
        .add_component_definition(ComponentDefinition::new("Middle", middle_root))
        .unwrap();

    let mut instance = ComponentNode::from_definition(middle_id);
    instance.properties.insert(
        "background".to_string(),
        PropertyValue::String("#FF0000".to_string()),
    );

    let result = resolve_component_properties(&document, &instance).unwrap();

    assert_eq!(
        result.get("background"),
        Some(&PropertyValue::String("#FF0000".to_string()))
    );
    assert_eq!(
        result.get("foreground"),
        Some(&PropertyValue::String("#FFFFFF".to_string()))
    );
    assert_eq!(result.get("padding"), Some(&PropertyValue::Integer(12)));
}

#[test]
fn resolver_reports_circular_shared_definitions() {
    let mut document = Document::new("Circular Definitions");

    let first_id = morivis_document::ComponentDefinitionId::new();
    let second_id = morivis_document::ComponentDefinitionId::new();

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

    let instance = ComponentNode::from_definition(first_id);

    assert_eq!(
        resolve_component_properties(&document, &instance),
        Err(morivis_document::resolver::ResolvePropertiesError::CircularDefinition(first_id))
    );
}

#[test]
fn resolver_rejects_shared_definition_expansion_over_limit() {
    let mut document = Document::new("Deep Shared Definitions");
    let ids: Vec<_> = (0..130)
        .map(|_| morivis_document::ComponentDefinitionId::new())
        .collect();

    for index in 0..ids.len() {
        let root = if let Some(next_id) = ids.get(index + 1) {
            ComponentNode::from_definition(*next_id)
        } else {
            ComponentNode::new("leaf")
        };

        document.shared_components.insert(
            ids[index],
            ComponentDefinition {
                id: ids[index],
                name: format!("Definition {index}"),
                root,
            },
        );
    }

    let instance = ComponentNode::from_definition(ids[0]);
    let result = resolve_component_properties(&document, &instance);

    assert!(matches!(
        result,
        Err(
            morivis_document::resolver::ResolvePropertiesError::DefinitionDepthExceeded {
                max_depth: 128,
                ..
            }
        )
    ));
}
