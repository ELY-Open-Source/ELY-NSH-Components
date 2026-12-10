//! 1915 ServerSidebar: generated from compose; renders and answers its checks.

use ely_social::{ServerSidebarVariant, server_sidebar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(server_sidebar().servers(vec!["Home".into(), "Runners".into()]).variant(ServerSidebarVariant::Expanded).on_change(move |i: &u32| said.set(format!("server {i}").into())))))
}

#[test]
fn server_sidebar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/Runners/i >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:server 1").unwrap(), "missing {}; on screen: {:?}", "text:said:server 1", app.screen().texts());
}
