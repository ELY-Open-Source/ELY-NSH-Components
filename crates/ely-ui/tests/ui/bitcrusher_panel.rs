//! 1360 BitcrusherPanel: generated from compose; renders and answers its checks.

use ely_audio::{bitcrusher_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bitcrusher_panel().bits(8.0).rate(12.0).mix(0.5))))
}

#[test]
fn bitcrusher_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/8-12/").unwrap(), "missing {}; on screen: {:?}", "label:/8-12/", app.screen().texts());
}
