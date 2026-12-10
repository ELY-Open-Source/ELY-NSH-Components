//! 0546 PosTerminalScreen: generated from compose; renders and answers its checks.

use ely_banking::{pos_terminal_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(pos_terminal_screen().serial(4821).currency("USD").on_charge(move |v: &f64| said.set(format!("charge {v:.2}").into())))))
}

#[test]
fn pos_terminal_screen_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:2").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:5").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:OK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:charge 1.25").unwrap(), "missing {}; on screen: {:?}", "text:said:charge 1.25", app.screen().texts());
}
