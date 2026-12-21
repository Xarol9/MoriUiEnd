use morivis_document::{
    GlobalSettings, LayoutSettings, PageSettings, PropertyValue, ResponsiveSettings,
};

#[test]
fn inherits_global_settings_when_page_has_no_overrides() {
    let global = GlobalSettings {
        layout: LayoutSettings {
            width: Some(1200.0),
            height: Some(800.0),
        },
        responsive: ResponsiveSettings {
            enabled: Some(true),
        },
        theme: Some("dark".to_string()),
        ..Default::default()
    };

    let resolved = global.resolve_page(&PageSettings::default());

    assert_eq!(resolved.layout.width, Some(1200.0));
    assert_eq!(resolved.layout.height, Some(800.0));
    assert_eq!(resolved.responsive.enabled, Some(true));
    assert_eq!(resolved.theme.as_deref(), Some("dark"));
}

#[test]
fn page_overrides_only_specified_layout_fields() {
    let global = GlobalSettings {
        layout: LayoutSettings {
            width: Some(1200.0),
            height: Some(800.0),
        },
        ..Default::default()
    };

    let page = PageSettings {
        layout: Some(LayoutSettings {
            width: Some(900.0),
            height: None,
        }),
        ..Default::default()
    };

    let resolved = global.resolve_page(&page);

    assert_eq!(resolved.layout.width, Some(900.0));
    assert_eq!(resolved.layout.height, Some(800.0));
}

#[test]
fn page_overrides_responsive_setting() {
    let global = GlobalSettings {
        responsive: ResponsiveSettings {
            enabled: Some(true),
        },
        ..Default::default()
    };

    let page = PageSettings {
        responsive: Some(ResponsiveSettings {
            enabled: Some(false),
        }),
        ..Default::default()
    };

    let resolved = global.resolve_page(&page);

    assert_eq!(resolved.responsive.enabled, Some(false));
}

#[test]
fn page_theme_overrides_global_theme() {
    let global = GlobalSettings {
        theme: Some("dark".to_string()),
        ..Default::default()
    };

    let page = PageSettings {
        theme: Some("light".to_string()),
        ..Default::default()
    };

    let resolved = global.resolve_page(&page);

    assert_eq!(resolved.theme.as_deref(), Some("light"));
}

#[test]
fn page_default_values_override_global_values_by_key() {
    let mut global = GlobalSettings::default();
    global
        .default_values
        .insert("font_size".to_string(), PropertyValue::Integer(14));
    global.default_values.insert(
        "font_family".to_string(),
        PropertyValue::String("Inter".to_string()),
    );

    let mut page = PageSettings::default();
    page.default_values
        .insert("font_size".to_string(), PropertyValue::Integer(18));

    let resolved = global.resolve_page(&page);

    assert_eq!(
        resolved.default_values.get("font_size"),
        Some(&PropertyValue::Integer(18))
    );
    assert_eq!(
        resolved.default_values.get("font_family"),
        Some(&PropertyValue::String("Inter".to_string()))
    );
}
