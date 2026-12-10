//! 1563 EvCharger: generated from compose; renders and answers its checks.

use ely_home::{ev_charger};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ev_charger().connected(true).charge(64.0).kw(7.2).amps(32.0).on_run(move |v: &bool| said.set(format!("run {v}").into())))))
}

#[test]
fn ev_charger_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START CHARGING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run true").unwrap(), "missing {}; on screen: {:?}", "text:said:run true", app.screen().texts());
}
