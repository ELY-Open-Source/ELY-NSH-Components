//! 1614 LocalApiToggle: generated from compose; renders and answers its checks.

use ely_home::{local_api_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(local_api_toggle().sample("curl http://hub.local/api/devices").on_change(move |v: &bool| said.set(format!("api {v}").into())))))
}

#[test]
fn local_api_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Local API/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:api true").unwrap(), "missing {}; on screen: {:?}", "text:said:api true", app.screen().texts());
}
