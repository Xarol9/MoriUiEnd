use morivis_document::Document;

#[test]
fn document_can_add_and_find_pages() {
    let mut document = Document::new("Test Project");

    let home_id = document.add_page("Home");
    let settings_id = document.add_page("Settings");

    assert_eq!(document.pages.len(), 2);
    assert_ne!(home_id, settings_id);

    assert_eq!(document.get_page(home_id).unwrap().name, "Home");
    assert_eq!(document.get_page(settings_id).unwrap().name, "Settings");
}

#[test]
fn document_can_edit_and_remove_pages() {
    let mut document = Document::new("Test Project");

    let page_id = document.add_page("Home");

    let page = document.get_page_mut(page_id).unwrap();
    page.name = "Dashboard".to_string();

    assert_eq!(document.get_page(page_id).unwrap().name, "Dashboard");

    let removed = document.remove_page(page_id).unwrap();

    assert_eq!(removed.name, "Dashboard");
    assert!(document.get_page(page_id).is_none());
    assert!(document.pages.is_empty());
}

#[test]
fn document_can_reorder_pages() {
    let mut document = Document::new("Test Project");

    let home_id = document.add_page("Home");
    let settings_id = document.add_page("Settings");
    let profile_id = document.add_page("Profile");

    assert!(document.move_page(profile_id, 0));

    assert_eq!(document.pages[0].id, profile_id);
    assert_eq!(document.pages[1].id, home_id);
    assert_eq!(document.pages[2].id, settings_id);
}

#[test]
fn document_rejects_invalid_page_moves() {
    let mut document = Document::new("Test Project");

    let page_id = document.add_page("Home");

    assert!(!document.move_page(page_id, 1));
    assert!(!document.move_page(morivis_document::PageId::new(), 0));

    assert_eq!(document.pages.len(), 1);
    assert_eq!(document.pages[0].id, page_id);
}

#[test]
fn document_pages_serialization_roundtrip() {
    let mut document = Document::new("Test Project");

    document.add_page("Home");
    document.add_page("Settings");
    document.add_page("Profile");

    let json = serde_json::to_string_pretty(&document).unwrap();
    let restored: Document = serde_json::from_str(&json).unwrap();

    assert_eq!(document, restored);
}
