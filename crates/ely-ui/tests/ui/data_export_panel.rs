//! 1132 DataExportPanel: generated from compose; renders and answers its checks.

use ely_saas::{data_export_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(data_export_panel().sets(vec!["Members".into(), "Invoices".into()]).on_export(move |e: &ely_saas::DataExportPanelEvent| { if let ely_saas::DataExportPanelEvent::Export(s, f, _) = e { said.set(format!("export {s:?} {f}").into()) } }))))
}

#[test]
fn data_export_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Invoices").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:JSON").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:START EXPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export [\"Invoices\"] 1").unwrap(), "missing {}; on screen: {:?}", "text:said:export [\"Invoices\"] 1", app.screen().texts());
}
