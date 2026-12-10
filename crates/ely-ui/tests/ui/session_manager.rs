//! 1096 SessionManager: generated from compose; renders and answers its checks.

use ely_saas::{session_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(session_manager().devices(vec!["MacBook".into(), "iPhone".into()]).places(vec!["Oslo".into(), "Bergen".into()]).times(vec!["now".into(), "2d".into()]).on_revoke(move |i: &u32| said.set(format!("revoke {i}").into())))))
}

#[test]
fn session_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:IPHONE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REVOKE IPHONE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REVOKE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:revoke 1").unwrap(), "missing {}; on screen: {:?}", "text:said:revoke 1", app.screen().texts());
}
