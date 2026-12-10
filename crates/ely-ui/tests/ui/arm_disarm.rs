//! 1546 ArmDisarm: generated from compose; renders and answers its checks.

use ely_home::{arm_disarm};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arm_disarm().mode(2).until(1.0).on_change(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn arm_disarm_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ARMED").unwrap(), "missing {}; on screen: {:?}", "text:ARMED", app.screen().texts());
    app.press("text:DISARM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 0").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 0", app.screen().texts());
}
