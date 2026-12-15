//! The data browser: opening a table, inspecting a record, and turning an
//! edited field into an intent in a mod.

use super::app;
use crate::mod_engine::tests::fixture;
use crate::ui::Action;

/// Selecting a record in the data browser shows its decoded fields.
#[test]
fn data_browser_tab_and_record_inspection() {
    use crate::ui::DataBrowserAction;

    let fx = fixture();
    let mut app = app(&fx);

    // 1. Switch to Data Browser tab
    app.dispatch(Action::SwitchTab(crate::ui::Tab::DataBrowser));
    assert_eq!(app.tab, crate::ui::Tab::DataBrowser);

    // 2. Mock a loaded table and records in browser state
    let key = 0x0601u16;
    let price = 1500u64;
    let mut body = Vec::new();
    body.extend_from_slice(&key.to_le_bytes());
    body.extend_from_slice(&0u32.to_le_bytes());
    let payload = body.len();
    body.push(0); // _isBlocked (false)
    body.extend_from_slice(&price.to_le_bytes()); // _increasePrice
    body.push(1);
    let end = body.len();

    app.data_browser.selected_table = Some("wantedinfo".into());
    app.data_browser.records = vec![crate::tables::Record {
        start: 0,
        key: key as u64,
        name: "target_01".into(),
        payload,
        end,
    }];
    app.data_browser.body = body;

    // 3. Select record
    app.dispatch(Action::DataBrowser(DataBrowserAction::SelectRecord(
        key as u64,
    )));
    assert_eq!(app.data_browser.selected_record, Some(key as u64));

    let inspected = app
        .data_browser
        .inspected
        .as_ref()
        .expect("inspected record");
    assert_eq!(inspected.name, "target_01");
    assert_eq!(inspected.key, key as u64);
    assert_eq!(inspected.fields.len(), 3);
    assert_eq!(inspected.fields[0].name, "_isBlocked");
    assert_eq!(inspected.fields[0].value, "false");
    assert_eq!(inspected.fields[1].name, "_increasePrice");
    assert_eq!(inspected.fields[1].value, "1500");
}

/// A field edit from the data browser is written into a mod's intent file.
#[test]
fn inject_change_from_browser_into_mod() {
    use crate::ui::DataBrowserAction;

    let fx = fixture();
    let mut app = app(&fx);

    // 1. Start an edit on a field
    let edit = crate::ui::ActiveFieldEdit {
        field_name: "_increasePrice".into(),
        field_type: "u64".into(),
        original_value: "1500".into(),
        new_value: "9999".into(),
        is_raw: false,
        rel_offset: 1,
        original_hex: "dc05000000000000".into(),
    };
    app.dispatch(Action::DataBrowser(DataBrowserAction::StartFieldEdit(edit)));
    assert!(app.data_browser.active_edit.is_some());

    // 2. Dispatch AddChangeToMod
    app.dispatch(Action::DataBrowser(DataBrowserAction::AddChangeToMod {
        mod_name: "BountyBoost".into(),
        table_stem: "wantedinfo".into(),
        record_name: "target_01".into(),
        record_key: 0x0601,
        field_name: Some("_increasePrice".into()),
        new_value: "9999".into(),
        is_raw: false,
        rel_offset: 1,
        original_hex: "dc05000000000000".into(),
    }));

    // 3. Edit should be closed and mod selected
    assert!(app.data_browser.active_edit.is_none());
    assert_eq!(app.mods.selected.as_deref(), Some("BountyBoost"));

    // 4. Staging file should contain the injected format-3 intent
    let file = fx
        .staging
        .join("BountyBoost")
        .join("BountyBoost.field.json");
    assert!(file.exists());
    let text = std::fs::read_to_string(&file).expect("read file");
    let json = crate::patch::document::check(&text).expect("valid format 3 mod");
    assert_eq!(json.patches.len(), 1);
    assert_eq!(json.patches[0].fields.len(), 1);
    let intent = &json.patches[0].fields[0];
    assert_eq!(intent.field.as_deref(), Some("_increasePrice"));
    assert_eq!(intent.new, serde_json::json!(9999));
    assert_eq!(intent.entry.as_deref(), Some("target_01"));
    assert_eq!(intent.key, Some(0x0601));
}
