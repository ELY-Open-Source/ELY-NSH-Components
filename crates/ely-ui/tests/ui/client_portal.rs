//! 1481 ClientPortal: generated from compose; renders and answers its checks.

use ely_video::{client_portal};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(client_portal().client("Northline TV").projects(vec!["Harbour doc".into()]).states(vec!["In review".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn client_portal_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/harbour doc/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
