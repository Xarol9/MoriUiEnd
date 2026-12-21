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
