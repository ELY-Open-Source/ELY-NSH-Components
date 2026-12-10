//! 1258 OutlinePanel: generated from compose; renders and answers its checks.

use ely_devtools::{outline_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(outline_panel().symbols(vec!["Config".into(), "load".into()]).kinds(vec!["struct".into(), "fn".into()]).lines(vec![3, 12]).on_jump(move |l: &u32| said.set(format!("line {l}").into())))))
}

#[test]
fn outline_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOAD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:line 12").unwrap(), "missing {}; on screen: {:?}", "text:said:line 12", app.screen().texts());
}
