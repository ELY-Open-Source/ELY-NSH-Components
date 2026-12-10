//! 1685 RegenLevel: generated from compose; renders and answers its checks.

use ely_car::{regen_level};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(regen_level().level(1).power(0.4).on_one_pedal(move |v: &bool| said.set(format!("pedal {v}").into())))))
}

#[test]
fn regen_level_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/One-pedal drive/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pedal true").unwrap(), "missing {}; on screen: {:?}", "text:said:pedal true", app.screen().texts());
}
