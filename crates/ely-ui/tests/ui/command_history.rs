//! 1268 CommandHistory: generated from compose; renders and answers its checks.

use ely_devtools::{command_history};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(command_history().commands(vec!["cargo test".into(), "git status".into()]).codes(vec![0, 0]).durations(vec!["12 s".into(), "0.1 s".into()]).times(vec!["09:12".into(), "09:10".into()]).on_run(move |i: &u32| said.set(format!("run {i}").into())))))
}

#[test]
fn command_history_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN AGAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run 0").unwrap(), "missing {}; on screen: {:?}", "text:said:run 0", app.screen().texts());
}
