//! 2394 WellheadStatus: generated from compose; renders and answers its checks.

use ely_energy::{wellhead_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wellhead_status().well("W-17").pressures(vec!["1840 psi".into()]).flowing(vec![0]))))
}

#[test]
fn wellhead_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1840 psi").unwrap(), "missing {}; on screen: {:?}", "text:1840 psi", app.screen().texts());
    assert!(app.screen().matches("label:/Master Open/i").unwrap(), "missing {}; on screen: {:?}", "label:/Master Open/i", app.screen().texts());
}
