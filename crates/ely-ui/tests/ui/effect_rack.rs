//! 1349 EffectRack: generated from compose; renders and answers its checks.

use ely_audio::{effect_rack};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(effect_rack().effects(vec!["Comp".into(), "Verb".into()]).widths(vec![8, 12]).total(84).on_add(move || said.set("add".into())))))
}

#[test]
fn effect_rack_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD EFFECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
