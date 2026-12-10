//! 2075 Crosshair: generated from compose; renders and answers its checks.

use ely_game::{crosshair};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crosshair().spread(20.0))))
}

#[test]
fn crosshair_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Crosshair offset").unwrap(), "missing {}; on screen: {:?}", "label:Crosshair offset", app.screen().texts());
    assert!(app.screen().matches("label:Spread").unwrap(), "missing {}; on screen: {:?}", "label:Spread", app.screen().texts());
}
