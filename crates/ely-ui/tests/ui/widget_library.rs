//! 1075 WidgetLibrary: generated from compose; renders and answers its checks.

use ely_saas::{widget_library};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(widget_library().names(vec!["Line chart".into(), "Funnel".into()]).kinds(vec![0, 0]).on_add(move |i: &u32| said.set(format!("add {i}").into()))))
}

#[test]
fn widget_library_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FUNNEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 1").unwrap(), "missing {}; on screen: {:?}", "text:said:add 1", app.screen().texts());
}
