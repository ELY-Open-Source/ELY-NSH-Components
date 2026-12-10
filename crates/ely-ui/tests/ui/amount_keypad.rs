//! 0496 AmountKeypad: generated from compose; renders and answers its checks.

use ely_banking::{amount_keypad};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(amount_keypad().currency("USD").max(100.0).on_done(move |v: &f64| said.set(format!("done {v:.2}").into()))))
}

#[test]
fn amount_keypad_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:2").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:.").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:5").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done 42.50").unwrap(), "missing {}; on screen: {:?}", "text:said:done 42.50", app.screen().texts());
}
