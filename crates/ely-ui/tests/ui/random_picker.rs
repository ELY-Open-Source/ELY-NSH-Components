//! 0962 RandomPicker: generated from compose; renders and answers its checks.

use ely_education::{random_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(random_picker().names(vec!["Omar".into(), "Lina".into()]).on_pick(move |_: &u32| said.set("picked".into()))))
}

#[test]
fn random_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PICK STUDENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:picked").unwrap(), "missing {}; on screen: {:?}", "text:said:picked", app.screen().texts());
}
