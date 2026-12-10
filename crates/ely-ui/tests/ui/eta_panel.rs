//! 1642 EtaPanel: generated from compose; renders and answers its checks.

use ely_car::{eta_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(eta_panel().arrival("14:32").minutes(18.0).done(60.0))))
}

#[test]
fn eta_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/14:32/").unwrap(), "missing {}; on screen: {:?}", "text:/14:32/", app.screen().texts());
}
