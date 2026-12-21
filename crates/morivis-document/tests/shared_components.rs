use morivis_document::{ComponentDefinition, ComponentNode, Document};

#[test]
fn document_can_add_and_find_shared_components() {
    let mut document = Document::new("Test Document");

    let definition = ComponentDefinition::new("Primary Button", ComponentNode::new("button"));

    let expected_id = definition.id;

    let result = document.add_component_definition(definition);

    assert_eq!(result, Ok(expected_id));

    let stored = document.get_component_definition(expected_id);

    assert!(stored.is_some());
    assert_eq!(stored.unwrap().name, "Primary Button");
}

#[test]
fn document_rejects_duplicate_shared_component_ids() {
    let mut document = Document::new("Test Document");

    let definition = ComponentDefinition::new("Primary Button", ComponentNode::new("button"));

    let duplicate = definition.clone();
    let expected_id = definition.id;

    assert_eq!(
        document.add_component_definition(definition),
        Ok(expected_id)
    );

    let result = document.add_component_definition(duplicate);

    assert!(result.is_err());

    assert_eq!(
        document.get_component_definition(expected_id).unwrap().name,
        "Primary Button"
    );

    assert_eq!(document.shared_components.len(), 1);
}

#[test]
fn document_can_mutate_shared_component_definition() {
    let mut document = Document::new("Test Document");

    let definition = ComponentDefinition::new("Primary Button", ComponentNode::new("button"));

    let id = document.add_component_definition(definition).unwrap();

    let stored = document.get_component_definition_mut(id).unwrap();
    stored.name = "Updated Button".to_string();

    assert_eq!(
        document.get_component_definition(id).unwrap().name,
        "Updated Button"
    );
}
