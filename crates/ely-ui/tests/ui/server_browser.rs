//! 2136 ServerBrowser: generated from compose; renders and answers its checks.

use ely_game::{server_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(server_browser().rows(vec![vec!["Dock EU".into(), "Dock".into(), "8/16".into(), "24".into()]]).on_refresh(move || said.set("refresh".into())))))
}

#[test]
fn server_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Refresh server list").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:refresh").unwrap(), "missing {}; on screen: {:?}", "text:said:refresh", app.screen().texts());
}
