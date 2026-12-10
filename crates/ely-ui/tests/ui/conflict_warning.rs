//! 1593 ConflictWarning: generated from compose; renders and answers its checks.

use ely_home::{conflict_warning};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(conflict_warning().device("Hall light").on_resolve(move |k: &u32| said.set(format!("keep {k}").into())))))
}

#[test]
fn conflict_warning_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EDIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:keep 2").unwrap(), "missing {}; on screen: {:?}", "text:said:keep 2", app.screen().texts());
}
