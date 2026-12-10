//! 1259 SearchPanel: generated from compose; renders and answers its checks.

use ely_devtools::{search_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(search_panel().query("Todo").files(vec!["a.rs".into()]).owners(vec![0, 0]).lines(vec!["// todo: fix".into(), "let x = 1;".into()]).numbers(vec![3, 4]).on_open(move |i: &u32| said.set(format!("hit {i}").into())))))
}

#[test]
fn search_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hit 0").unwrap(), "missing {}; on screen: {:?}", "text:said:hit 0", app.screen().texts());
}
