//! 1191 CanaryProgress: generated from compose; renders and answers its checks.

use ely_devtools::{canary_progress};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(canary_progress().steps(vec!["5%".into(), "50%".into(), "100%".into()]).reached(1).share(50.0).errors(vec![0.4, 0.3]).on_abort(move || said.set("abort".into()))))
}

#[test]
fn canary_progress_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0.40%").unwrap(), "missing {}; on screen: {:?}", "text:0.40%", app.screen().texts());
    app.press("text:ABORT CANARY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:abort").unwrap(), "missing {}; on screen: {:?}", "text:said:abort", app.screen().texts());
}
