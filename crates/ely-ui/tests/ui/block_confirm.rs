//! 1944 BlockConfirm: generated from compose; renders and answers its checks.

use ely_social::{block_confirm};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(block_confirm().open(true).name("spammer42").on_block(move |v: &bool| said.set(format!("block {v}").into())))))
}

#[test]
fn block_confirm_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BLOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:block false").unwrap(), "missing {}; on screen: {:?}", "text:said:block false", app.screen().texts());
}
