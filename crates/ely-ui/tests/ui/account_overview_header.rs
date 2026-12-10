//! 0456 AccountOverviewHeader: generated from compose; renders and answers its checks.

use ely_finance::{account_overview_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_overview_header().holder("A. LEE").account("•••• 4821").tier("PRO").on_settings(move || said.set("settings".into()))))
}

#[test]
fn account_overview_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:A. LEE").unwrap(), "missing {}; on screen: {:?}", "text:A. LEE", app.screen().texts());
    app.press("label:Account settings").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:settings").unwrap(), "missing {}; on screen: {:?}", "text:said:settings", app.screen().texts());
}
