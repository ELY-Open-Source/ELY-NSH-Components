//! 1823 ShareLocation: generated from compose; renders and answers its checks.

use ely_travel::{share_location};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(share_location().link("https://map.example/l/4fz").on_duration(move |i: &u32| said.set(format!("for {i}").into())))))
}

#[test]
fn share_location_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UNTIL OFF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:for 2").unwrap(), "missing {}; on screen: {:?}", "text:said:for 2", app.screen().texts());
}
