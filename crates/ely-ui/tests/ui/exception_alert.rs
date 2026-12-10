//! 0709 ExceptionAlert: generated from compose; renders and answers its checks.

use ely_logistics::{exception_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exception_alert().kind(1).reason("CARTON CRUSHED").on_resolve(move |i: &u32| said.set(format!("resolve {i}").into()))))
}

#[test]
fn exception_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CARTON CRUSHED").unwrap(), "missing {}; on screen: {:?}", "text:CARTON CRUSHED", app.screen().texts());
    app.press("text:APPLY ACTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolve 0").unwrap(), "missing {}; on screen: {:?}", "text:said:resolve 0", app.screen().texts());
}
