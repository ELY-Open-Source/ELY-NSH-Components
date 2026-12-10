//! 1299 AuxReturn: generated from compose; renders and answers its checks.

use ely_audio::{aux_return};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(aux_return().name("Hall").effects(vec!["Plate".into(), "Hall".into()]).level(0.5).pan(0.5).on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[test]
fn aux_return_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mute true").unwrap(), "missing {}; on screen: {:?}", "text:said:mute true", app.screen().texts());
}
