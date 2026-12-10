//! 1599 WifiProvision: generated from compose; renders and answers its checks.

use ely_home::{wifi_provision};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wifi_provision().networks(vec!["Maple-5G".into()]).bars(3).on_connect(move |_: &String| said.set("connect".into())))))
}

#[test]
fn wifi_provision_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONNECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:connect").unwrap(), "missing {}; on screen: {:?}", "text:said:connect", app.screen().texts());
}
