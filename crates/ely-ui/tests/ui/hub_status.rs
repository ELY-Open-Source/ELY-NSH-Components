//! 1604 HubStatus: generated from compose; renders and answers its checks.

use ely_home::{hub_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hub_status().connected(true).values(vec!["12 d".into(), "48".into(), "9%".into(), "41%".into()]))))
}

#[test]
fn hub_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/12 d/").unwrap(), "missing {}; on screen: {:?}", "text:/12 d/", app.screen().texts());
}
