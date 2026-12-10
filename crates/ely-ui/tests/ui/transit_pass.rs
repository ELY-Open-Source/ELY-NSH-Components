//! 1756 TransitPass: generated from compose; renders and answers its checks.

use ely_travel::{transit_pass};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transit_pass().code("PASS-2041").holder("A. Rahman"))))
}

#[test]
fn transit_pass_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/a\\. rahman/i").unwrap(), "missing {}; on screen: {:?}", "text:/a\\. rahman/i", app.screen().texts());
}
