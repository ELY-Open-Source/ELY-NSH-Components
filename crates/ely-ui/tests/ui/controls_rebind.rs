//! 2098 ControlsRebind: generated from compose; renders and answers its checks.

use ely_game::{controls_rebind};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(controls_rebind().actions(vec!["Jump".into(), "Crouch".into()]).keys(vec!["Space".into(), "C".into()]).on_listen(move |i: &u32| said.set(format!("listen {i}").into())))))
}

#[test]
fn controls_rebind_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:C").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:listen 1").unwrap(), "missing {}; on screen: {:?}", "text:said:listen 1", app.screen().texts());
}
