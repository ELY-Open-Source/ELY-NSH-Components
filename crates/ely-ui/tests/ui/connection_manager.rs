//! 1231 ConnectionManager: generated from compose; renders and answers its checks.

use ely_devtools::{connection_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(connection_manager().names(vec!["prod".into(), "local".into()]).hosts(vec!["db:5432".into(), "localhost:5432".into()]).states(vec![0, 1]).on_connect(move |i: &u32| said.set(format!("conn {i}").into())))))
}

#[test]
fn connection_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONNECT >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:conn 1").unwrap(), "missing {}; on screen: {:?}", "text:said:conn 1", app.screen().texts());
}
