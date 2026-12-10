//! 1342 NormalizeDialog: generated from compose; renders and answers its checks.

use ely_audio::{normalize_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(normalize_dialog().open(true).peak(-6.0).target(-1.0).on_apply(move |e: &ely_audio::NormalizeDialogEvent| { if let ely_audio::NormalizeDialogEvent::Apply(m, t) = e { said.set(format!("apply {m} {t}").into()) } })))
}

#[test]
fn normalize_dialog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\\+5.0/").unwrap(), "missing {}; on screen: {:?}", "text:/\\+5.0/", app.screen().texts());
    app.press("text:NORMALIZE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply 0 -1").unwrap(), "missing {}; on screen: {:?}", "text:said:apply 0 -1", app.screen().texts());
}
