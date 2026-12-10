//! 0606 ArTryOnButton: generated from compose; renders and answers its checks.

use ely_commerce::{ar_try_on_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ar_try_on_button().product("CAP")))
}

#[test]
fn ar_try_on_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIEW IN ROOM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:AR UNAVAILABLE").unwrap(), "missing {}; on screen: {:?}", "text:AR UNAVAILABLE", app.screen().texts());
}
