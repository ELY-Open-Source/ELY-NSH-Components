//! 1698 CableLockStatus: generated from compose; renders and answers its checks.

use ely_car::{cable_lock_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cable_lock_status().checked(true).on_keep(move |i: &u32| said.set(format!("keep {i}").into())))))
}

#[test]
fn cable_lock_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ALWAYS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:keep 1").unwrap(), "missing {}; on screen: {:?}", "text:said:keep 1", app.screen().texts());
}
