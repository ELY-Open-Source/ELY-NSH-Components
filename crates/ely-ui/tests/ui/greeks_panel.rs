//! 0442 GreeksPanel: generated from compose; renders and answers its checks.

use ely_finance::{greeks_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(greeks_panel().greeks(vec![0.42, 0.03, -12.0, 8.1, 0.6])).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn greeks_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Delta and gamma curve").unwrap(), "missing {}; on screen: {:?}", "label:Delta and gamma curve", app.screen().texts());
}
