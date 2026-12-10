//! 1216 ApiRequestBuilder: generated from compose; renders and answers its checks.

use ely_devtools::{api_request_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(api_request_builder().url("https://api.acme.dev/users").headers(vec!["Accept=application/json".into()]).on_send(move |e: &ely_devtools::ApiRequestBuilderEvent| { let ely_devtools::ApiRequestBuilderEvent::Send(m, u, h, _) = e; said.set(format!("send {m} {} {}", u.len(), h.len()).into()) }))))
}

#[test]
fn api_request_builder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEND REQUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 0 26 1").unwrap(), "missing {}; on screen: {:?}", "text:said:send 0 26 1", app.screen().texts());
}
