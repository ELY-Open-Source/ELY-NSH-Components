//! 1265 CallStackPanel: generated from compose; renders and answers its checks.

use ely_devtools::{call_stack_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(call_stack_panel().threads(vec!["main".into()]).functions(vec!["parse".into(), "main".into()]).files(vec!["p.rs".into(), "m.rs".into()]).lines(vec![7, 3]).modules(vec!["app::p".into(), "app".into()]).on_frame(move |i: &u32| said.set(format!("frame {i}").into())))))
}

#[test]
fn call_stack_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:app::p").unwrap(), "missing {}; on screen: {:?}", "text:app::p", app.screen().texts());
    app.press("text:MAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:frame 1").unwrap(), "missing {}; on screen: {:?}", "text:said:frame 1", app.screen().texts());
}
