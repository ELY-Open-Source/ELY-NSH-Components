//! 1174 LabelManager: generated from compose; renders and answers its checks.

use ely_devtools::{label_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(label_manager().names(vec!["bug".into(), "docs".into()]).on_remove(move |i: &u32| said.set(format!("remove {i}").into()))))
}

#[test]
fn label_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/docs$/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remove 1").unwrap(), "missing {}; on screen: {:?}", "text:said:remove 1", app.screen().texts());
}
