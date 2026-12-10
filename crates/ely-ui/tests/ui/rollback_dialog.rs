//! 1190 RollbackDialog: generated from compose; renders and answers its checks.

use ely_devtools::{rollback_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(rollback_dialog().current("v3").versions(vec!["v2".into(), "v1".into()]).dates(vec!["1d".into(), "3d".into()]).on_rollback(move |i: &u32| said.set(format!("back {i}").into())))))
}

#[test]
fn rollback_dialog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ROLL BACK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:v1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:HOLD TO ROLL BACK").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO ROLL BACK", app.screen().texts());
}
