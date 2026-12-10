//! 0443 ConcentrationWarning: generated from compose; renders and answers its checks.

use ely_finance::{concentration_warning};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(concentration_warning().positions(vec!["NVDA".into()]).weights(vec![28.0]).cap(20.0).on_review(move || said.set("review".into()))))
}

#[test]
fn concentration_warning_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Review weights").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:review").unwrap(), "missing {}; on screen: {:?}", "text:said:review", app.screen().texts());
}
