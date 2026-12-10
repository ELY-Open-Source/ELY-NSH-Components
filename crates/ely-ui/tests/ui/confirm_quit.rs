//! 2107 ConfirmQuit: generated from compose; renders and answers its checks.

use ely_game::{confirm_quit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(confirm_quit().open(true).since("12 min").on_stay(move || said.set("stay".into())))))
}

#[test]
fn confirm_quit_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:STAY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stay").unwrap(), "missing {}; on screen: {:?}", "text:said:stay", app.screen().texts());
}
