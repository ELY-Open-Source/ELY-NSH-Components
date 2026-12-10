//! 1508 CurtainControl: generated from compose; renders and answers its checks.

use ely_home::{curtain_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(curtain_control().name("Bay window").position(50.0).on_act(move |k: &u32| said.set(format!("act {k}").into())))))
}

#[test]
fn curtain_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:STOP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 1").unwrap(), "missing {}; on screen: {:?}", "text:said:act 1", app.screen().texts());
}
