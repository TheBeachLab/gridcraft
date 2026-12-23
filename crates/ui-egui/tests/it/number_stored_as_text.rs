//! A number stored as text gets Excel's green corner and a warning button whose menu converts it (#1994).

use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn harness(active: &str) -> Harness {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "B2", "input": "'123"})).unwrap();
    s.execute("cell.set", json!({"cell": "B3", "input": "'abc"})).unwrap();
    s.execute("selection.set", json!({"cell": active})).unwrap();
    let mut h = crate::common::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        crate::common::app(s),
    );
    h.run_steps(4);
    h
}

#[test]
fn the_warning_button_converts_a_number_stored_as_text() {
    let mut h = harness("B2");
    h.get_by_label("Error checking options").click();
    h.run_steps(3);
    h.get_by_label("Convert to Number").click();
    h.run_steps(3);
    let v = h.state_mut().session.execute("cell.get", json!({"cell": "B2"})).unwrap()["value"].clone();
    assert_eq!(v, json!(123.0));
    assert!(h.query_by_label("Error checking options").is_none(), "the button goes once the number is a number");
}

#[test]
fn a_pivottable_report_gets_no_button_on_its_number_labels() {
    for (cell, flagged) in [("H1", true), ("F1", false)] {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("range.setValues", json!({"range": "A1", "values": [["Month", "Sales"], [3, 10], [7, 20]]})).unwrap();
        let p = json!({"source": "Sheet1!A1:B3", "destination": "Sheet1!E3", "values": ["Sales"], "filters": ["Month"]});
        s.execute("insert.pivotTable", p).unwrap();
        s.execute("pivot.filter", json!({"field": "Month", "selected": ["3"]})).unwrap();
        s.execute("cell.set", json!({"cell": "H1", "input": "'3"})).unwrap();
        s.execute("selection.set", json!({"cell": cell})).unwrap();
        assert_eq!(s.execute("cell.get", json!({"cell": cell})).unwrap()["value"], json!("3"), "{cell} holds text");
        let h = crate::support::harness(s, 4);
        assert_eq!(h.query_by_label("Error checking options").is_some(), flagged, "{cell}");
    }
}

#[test]
fn text_that_is_not_a_number_gets_no_button() {
    let h = harness("B3");
    assert!(h.query_by_label("Error checking options").is_none());
}
