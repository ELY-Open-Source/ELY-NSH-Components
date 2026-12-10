//! 1980 UpNextList: generated from compose; renders and answers its checks.

use ely_media::{up_next_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(up_next_list().titles(vec!["Kites".into(), "Gulls".into()]).lengths(vec!["3:00".into(), "4:00".into()]).on_select(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn up_next_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GULLS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}
