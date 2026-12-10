//! 1098 ImpersonateBanner: generated from compose; renders and answers its checks.

use ely_saas::{impersonate_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(impersonate_banner().name("Ana Berg").until(0.0).on_exit(move || said.set("exit".into()))))
}

#[test]
fn impersonate_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EXIT SESSION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:exit").unwrap(), "missing {}; on screen: {:?}", "text:said:exit", app.screen().texts());
}
